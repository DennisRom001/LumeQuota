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
import urllib.request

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


def paquete(sufijo, carpeta=PAQUETES):
    hay = [f for f in carpeta.iterdir() if f.name.endswith(sufijo)]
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

    carpeta = pathlib.Path(os.environ["LOCALAPPDATA"]) / "LumeQuota"
    if sys.argv[1:] == ["actualizar"]:
        return actualizar_windows(carpeta, instaladas)

    print("== EXE")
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


def actualizar_windows(carpeta, instaladas):
    """Con el ratón, de la 1.9.0 de target/vieja a la última publicada."""
    import ctypes

    vieja = RAIZ / "target" / "vieja"
    pagina = "https://github.com/DennisRom001/LumeQuota/releases/latest/download/latest.json"
    publicada = json.load(urllib.request.urlopen(pagina, timeout=30))["version"]
    prefs = pathlib.Path(os.environ["APPDATA"]) / "LumeQuota" / "preferencias.conf"
    abiertas = lambda nombre: orden("tasklist", "/FI", f"IMAGENAME eq {nombre}", "/NH").count(nombre)

    def clic(x, y):
        ctypes.windll.user32.SetCursorPos(x, y)
        time.sleep(0.3)
        ctypes.windll.user32.mouse_event(2, 0, 0, 0, 0)
        time.sleep(0.1)
        ctypes.windll.user32.mouse_event(4, 0, 0, 0, 0)
        time.sleep(1)

    def pulsar(exe, nombre):
        prefs.parent.mkdir(exist_ok=True)
        prefs.write_text("tema=oscuro\nactualizaciones=si\nx=8\ny=8\n")
        subprocess.Popen([str(exe)])
        time.sleep(8)
        clic(80, 27)
        clic(315, 84)
        captura(f"{nombre}-antes")
        # Si la búsqueda aún no termina, se vuelve a pulsar.
        for _ in range(20):
            clic(285, 305)
            captura(f"{nombre}-avance")
            time.sleep(2)
            if not abiertas("lumequota.exe") or instaladas() != ["1.9.0"]:
                break

    print("== Actualizar EXE")
    orden(paquete("-setup.exe", vieja), "/S")
    esperar("instalada la 1.9.0", lambda: instaladas() == ["1.9.0"])
    pulsar(carpeta / "lumequota.exe", "actualizar-exe")
    esperar(f"actualizada a {publicada}", lambda: instaladas() == [publicada], 120)
    esperar("vuelve a abrirse una sola vez", lambda: abiertas("lumequota.exe") == 1)
    time.sleep(5)
    captura("actualizar-exe-despues")
    assert abiertas("lumequota.exe") == 1, "se cerró sola"
    orden("taskkill", "/F", "/IM", "lumequota.exe")
    orden(carpeta / "uninstall.exe", "/S")
    esperar("desinstalada", lambda: not instaladas() and not carpeta.exists())

    print("== Actualizar MSI")
    msi = paquete(".msi", vieja)
    antes = abiertas("msiexec.exe")
    orden("msiexec", "/i", msi, "/qn", "/norestart")
    esperar("instalada la 1.9.0", lambda: instaladas() == ["1.9.0"])
    pulsar(pathlib.Path(os.environ["PROGRAMFILES"]) / "LumeQuota" / "lumequota.exe", "actualizar-msi")
    descargado = pathlib.Path(tempfile.gettempdir()) / "LumeQuota-actualizacion" / f"LumeQuota_{publicada}_x64_en-US.msi"
    esperar("descargado el MSI", descargado.is_file)
    esperar("se cierra la app", lambda: abiertas("lumequota.exe") == 0)
    esperar("se abre el asistente", lambda: abiertas("msiexec.exe") > antes)
    def delante():
        texto = ctypes.create_unicode_buffer(200)
        ctypes.windll.user32.GetWindowTextW(ctypes.windll.user32.GetForegroundWindow(), texto, 200)
        return "LumeQuota" in texto.value

    esperar("el asistente queda delante", delante, 15)
    time.sleep(2)
    captura("actualizar-msi-asistente")
    orden("taskkill", "/F", "/IM", "msiexec.exe", falla=False)
    # El asistente es de Windows Installer: aquí se instala ese mismo archivo sin él.
    orden("msiexec", "/i", descargado, "/qn", "/norestart")
    esperar(f"actualizada a {publicada}", lambda: instaladas() == [publicada])
    orden("msiexec", "/x", descargado, "/qn", "/norestart")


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
