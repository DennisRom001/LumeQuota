"""Instala, abre y desinstala lo que hay en target/packager.

Solo para las máquinas desechables de GitHub Actions: usa la instalación real.
"""

import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time

RAIZ = pathlib.Path(__file__).resolve().parent.parent
PAQUETES = RAIZ / "target" / "packager"
CAPTURAS = RAIZ / "pruebas"
VERSION = re.search(r'^version = "([^"]+)"', (RAIZ / "Cargo.toml").read_text("utf-8"), re.M)[1]


def orden(*partes, falla=True, espera=300):
    partes = [str(p) for p in partes]
    print("$", *partes, flush=True)
    r = subprocess.run(partes, capture_output=True, text=True, errors="replace", timeout=espera)
    if falla and r.returncode:
        raise SystemExit(f"código {r.returncode}\n{r.stdout}\n{r.stderr}")
    return r.stdout.strip()


def esperar(que, prueba, segundos=60):
    limite = time.time() + segundos
    while time.time() < limite:
        if prueba():
            print("ok   ", que, flush=True)
            return
        time.sleep(0.5)
    captura("fallo")
    raise SystemExit(f"FALLO {que}")


def paquete(sufijo):
    hay = [f for f in PAQUETES.iterdir() if f.name.endswith(sufijo)]
    assert len(hay) == 1, (sufijo, hay)
    return hay[0]


def captura(nombre):
    CAPTURAS.mkdir(exist_ok=True)
    archivo = CAPTURAS / f"instalador-{nombre}.png"
    if sys.platform == "win32":
        orden("powershell", "-NoProfile", "-Command",
              "Add-Type -AssemblyName System.Drawing,System.Windows.Forms;"
              "$p=[Windows.Forms.Screen]::PrimaryScreen.Bounds;"
              "$b=New-Object Drawing.Bitmap $p.Width,$p.Height;"
              "[Drawing.Graphics]::FromImage($b).CopyFromScreen(0,0,0,0,$b.Size);"
              f"$b.Save('{archivo}')", falla=False)
    elif sys.platform == "darwin":
        orden("screencapture", "-x", archivo, falla=False)
    else:
        orden("import", "-window", "root", archivo, falla=False)


def abrir(programa, nombre):
    """La app debe seguir viva a los pocos segundos."""
    proceso = subprocess.Popen([str(programa), "--ejemplo"])
    time.sleep(5)
    captura(nombre)
    assert proceso.poll() is None, f"{programa} se cerró solo ({proceso.returncode})"
    print("ok    se abre y sigue abierta", flush=True)
    return proceso


def cerrar(proceso):
    proceso.terminate()
    proceso.wait(15)


def windows():
    import winreg

    def instaladas():
        hay = []
        base = r"Software\Microsoft\Windows\CurrentVersion\Uninstall"
        for raiz in (winreg.HKEY_CURRENT_USER, winreg.HKEY_LOCAL_MACHINE):
            with winreg.OpenKey(raiz, base) as clave:
                for i in range(winreg.QueryInfoKey(clave)[0]):
                    with winreg.OpenKey(clave, winreg.EnumKey(clave, i)) as app:
                        try:
                            if winreg.QueryValueEx(app, "DisplayName")[0] == "LumeQuota":
                                hay.append(winreg.QueryValueEx(app, "DisplayVersion")[0])
                        except OSError:
                            pass
        return hay

    def datos(exe):
        """Nombre, versión e ícono incrustados en el ejecutable."""
        CAPTURAS.mkdir(exist_ok=True)
        texto = orden("powershell", "-NoProfile", "-Command",
                      "Add-Type -AssemblyName System.Drawing;"
                      f"[Drawing.Icon]::ExtractAssociatedIcon('{exe}').ToBitmap().Save('{CAPTURAS / 'icono-exe.png'}');"
                      f"(Get-Item '{exe}').VersionInfo|Select ProductName,ProductVersion|ConvertTo-Json")
        assert json.loads(texto) == {"ProductName": "LumeQuota", "ProductVersion": VERSION}, texto

    print("== EXE")
    carpeta = pathlib.Path(os.environ["LOCALAPPDATA"]) / "LumeQuota"
    orden(paquete("-setup.exe"), "/S")
    esperar("instalada", lambda: instaladas() == [VERSION])
    datos(carpeta / "lumequota.exe")
    cerrar(abrir(carpeta / "lumequota.exe", "exe"))
    orden(carpeta / "uninstall.exe", "/S")
    esperar("desinstalada", lambda: not instaladas() and not carpeta.exists())

    print("== MSI")
    exe = pathlib.Path(os.environ["PROGRAMFILES"]) / "LumeQuota" / "lumequota.exe"
    orden("msiexec", "/i", paquete(".msi"), "/qn", "/norestart")
    esperar("instalada", lambda: instaladas() == [VERSION.split("-")[0]])
    cerrar(abrir(exe, "msi"))
    orden("msiexec", "/x", paquete(".msi"), "/qn", "/norestart")
    esperar("desinstalada", lambda: not instaladas() and not exe.exists())


def macos():
    app = pathlib.Path("/Applications/LumeQuota.app")
    exe = app / "Contents/MacOS/lumequota"
    disco = pathlib.Path(tempfile.mkdtemp())
    print("== DMG")
    orden("hdiutil", "attach", paquete(".dmg"), "-nobrowse", "-readonly", "-mountpoint", disco)
    orden("cp", "-R", disco / "LumeQuota.app", app)
    orden("hdiutil", "detach", disco)
    info = lambda clave: orden("defaults", "read", app / "Contents/Info", clave)
    assert info("CFBundleShortVersionString") == VERSION
    assert info("LSUIElement") == "1"
    orden("codesign", "--verify", "--deep", "--strict", app)
    assert sorted(orden("lipo", "-archs", exe).split()) == ["arm64", "x86_64"]
    orden("open", "-a", app, "--args", "--ejemplo")
    viva = lambda: bool(orden("pgrep", "-x", "lumequota", falla=False))
    esperar("se abre", viva)
    time.sleep(5)
    captura("dmg")
    assert viva(), "se cerró sola"
    orden("pkill", "-x", "lumequota")
    print("== app.tar.gz")
    orden("tar", "-xzf", paquete(".app.tar.gz"), "-C", disco)
    orden("codesign", "--verify", "--deep", "--strict", disco / "LumeQuota.app")


def linux():
    ventana = lambda: "lumequota" in orden("xwininfo", "-root", "-tree", falla=False).lower()
    print("== DEB")
    orden("sudo", "DEBIAN_FRONTEND=noninteractive", "apt-get", "install", "-y", paquete(".deb"), espera=900)
    assert orden("dpkg-query", "-W", "-f", "${Version}", "lume-quota") == VERSION.replace("-", "~")
    orden("desktop-file-validate", "/usr/share/applications/lumequota.desktop")
    proceso = abrir("/usr/bin/lumequota", "deb")
    esperar("tiene ventana", ventana)
    cerrar(proceso)
    orden("sudo", "apt-get", "remove", "-y", "lume-quota")
    assert not pathlib.Path("/usr/bin/lumequota").exists()

    print("== AppImage")
    imagen = paquete(".AppImage")
    imagen.chmod(0o755)
    proceso = abrir(imagen, "appimage")
    esperar("tiene ventana", ventana)
    cerrar(proceso)
    orden("pkill", "-x", "lumequota", falla=False)


if __name__ == "__main__":
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise SystemExit("Solo para GitHub Actions: instala y desinstala LumeQuota de verdad.")
    {"win32": windows, "darwin": macos, "linux": linux}[sys.platform]()
    print("Instaladores: correcto")
