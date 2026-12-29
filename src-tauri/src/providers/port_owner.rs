//! Who is listening on a local port?
//!
//! Loopback is shared by every account on the machine, so "something answers
//! on 127.0.0.1:4000" does not mean it is this user's LiteLLM proxy. Before
//! the proxy key is sent, [`is_trusted`] checks that every listener on the
//! port belongs to the current user (or to root on Linux, which could read
//! the key anyway). When the owner cannot be determined the answer is no.

/// Whether the port has a listener and all its listeners are trusted.
/// Blocking (reads OS tables; runs `lsof` on macOS).
pub fn is_trusted(port: u16) -> bool {
    imp::is_trusted(port)
}

#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, TCP_TABLE_OWNER_PID_LISTENER,
    };
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};
    use windows_sys::Win32::Security::{EqualSid, GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    pub fn is_trusted(port: u16) -> bool {
        let (Some(mut pids), Some(v6)) = (
            listener_pids::<MIB_TCPROW_OWNER_PID>(AF_INET, port, |r| (r.dwLocalPort, r.dwOwningPid)),
            listener_pids::<MIB_TCP6ROW_OWNER_PID>(AF_INET6, port, |r| (r.dwLocalPort, r.dwOwningPid)),
        ) else {
            return false;
        };
        pids.extend(v6);
        !pids.is_empty() && pids.into_iter().all(same_user)
    }

    /// PIDs listening on `port` for one address family; `None` on failure.
    fn listener_pids<Row>(family: u16, port: u16, fields: impl Fn(&Row) -> (u32, u32)) -> Option<Vec<u32>> {
        let mut size = 0u32;
        // The table can grow between the size query and the read: retry.
        for _ in 0..5 {
            // u32 storage: the table is a u32 count followed by rows of u32
            // and byte fields, so 4-byte alignment is enough.
            let mut buf = vec![0u32; (size as usize).div_ceil(4).max(1)];
            size = (buf.len() * 4) as u32;
            // SAFETY: `buf` is writable for `size` bytes, as passed.
            let rc = unsafe {
                GetExtendedTcpTable(
                    buf.as_mut_ptr().cast::<c_void>(),
                    &mut size,
                    0,
                    u32::from(family),
                    TCP_TABLE_OWNER_PID_LISTENER,
                    0,
                )
            };
            if rc != NO_ERROR {
                continue;
            }
            let fits = (buf.len() * 4 - 4) / std::mem::size_of::<Row>();
            let count = (buf[0] as usize).min(fits);
            // SAFETY: the call succeeded, so `count` rows (bounded by the
            // buffer) follow the count field, aligned to 4 bytes.
            let rows = unsafe { std::slice::from_raw_parts(buf.as_ptr().add(1).cast::<Row>(), count) };
            return Some(
                rows.iter()
                    .map(fields)
                    // The port is stored in network byte order in the low word.
                    .filter(|(p, _)| u16::from_be(*p as u16) == port)
                    .map(|(_, pid)| pid)
                    .collect(),
            );
        }
        None
    }

    struct Handle(HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: only wraps handles this module opened successfully.
            unsafe { CloseHandle(self.0) };
        }
    }

    /// `TOKEN_USER` of a process (8-byte aligned buffer). `None` when access
    /// is denied, as it is for another account's processes.
    fn token_user(process: HANDLE) -> Option<Vec<u64>> {
        let mut token: HANDLE = null_mut();
        // SAFETY: valid process handle; `token` receives the new handle.
        if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) } == 0 {
            return None;
        }
        let token = Handle(token);
        // TOKEN_USER plus the longest possible SID (68 bytes) fits in 256.
        let mut buf = vec![0u64; 32];
        let mut len = 0u32;
        // SAFETY: `buf` is writable for the length passed.
        let ok = unsafe {
            GetTokenInformation(token.0, TokenUser, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut len)
        };
        (ok != 0).then_some(buf)
    }

    fn same_user(pid: u32) -> bool {
        // SAFETY: plain call; a null result means failure.
        let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        if process.is_null() {
            return false;
        }
        let process = Handle(process);
        // SAFETY: GetCurrentProcess returns a pseudo-handle, never closed.
        let (Some(theirs), Some(ours)) = (token_user(process.0), token_user(unsafe { GetCurrentProcess() })) else {
            return false;
        };
        // SAFETY: both buffers hold a TOKEN_USER whose SID pointer refers into
        // the same, still-alive buffer.
        unsafe {
            EqualSid(
                (*theirs.as_ptr().cast::<TOKEN_USER>()).User.Sid,
                (*ours.as_ptr().cast::<TOKEN_USER>()).User.Sid,
            ) != 0
        }
    }
}

#[cfg(unix)]
fn current_uid() -> u32 {
    extern "C" {
        fn getuid() -> u32;
    }
    // SAFETY: getuid takes no arguments and cannot fail.
    unsafe { getuid() }
}

/// UIDs listening on `port` in a `/proc/net/tcp` or `/proc/net/tcp6` table.
#[cfg(any(target_os = "linux", test))]
fn listener_uids(table: &str, port: u16) -> Vec<u32> {
    const LISTEN: &str = "0A";
    table
        .lines()
        .skip(1)
        .filter_map(|line| {
            // sl local_address rem_address st tx:rx tr:when retrnsmt uid …
            let f: Vec<&str> = line.split_whitespace().collect();
            let local = u16::from_str_radix(f.get(1)?.rsplit(':').next()?, 16).ok()?;
            (local == port && *f.get(3)? == LISTEN).then(|| f.get(7)?.parse().ok()).flatten()
        })
        .collect()
}

#[cfg(target_os = "linux")]
mod imp {
    pub fn is_trusted(port: u16) -> bool {
        let Ok(v4) = std::fs::read_to_string("/proc/net/tcp") else { return false };
        // Missing when IPv6 is disabled.
        let v6 = std::fs::read_to_string("/proc/net/tcp6").unwrap_or_default();
        let mut uids = super::listener_uids(&v4, port);
        uids.extend(super::listener_uids(&v6, port));
        let me = super::current_uid();
        !uids.is_empty() && uids.iter().all(|&uid| uid == me || uid == 0)
    }
}

#[cfg(all(unix, not(target_os = "linux")))]
mod imp {
    use std::process::{Command, Stdio};

    /// macOS does not let another account share a port already in use, so one
    /// listener of ours is enough.
    pub fn is_trusted(port: u16) -> bool {
        Command::new("/usr/sbin/lsof")
            .args(["-nP", "-a", "-u", &super::current_uid().to_string(), &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-t"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .is_ok_and(|out| out.stdout.iter().any(u8::is_ascii_digit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_listener_is_trusted_and_a_closed_port_is_not() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(is_trusted(port));
        drop(listener);
        assert!(!is_trusted(port));
    }

    #[test]
    fn reads_the_owner_of_listening_sockets_only() {
        let table = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
            0: 0100007F:0FA0 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1001        0 11 1\n\
            1: 0100007F:0FA0 0100007F:C350 01 00000000:00000000 00:00000000 00000000  1002        0 12 1\n\
            2: 0100007F:0FA1 00000000:0000 0A 00000000:00000000 00:00000000 00000000  1003        0 13 1\n";
        assert_eq!(listener_uids(table, 4000), [1001]);
        assert!(listener_uids(table, 5000).is_empty());
    }
}
