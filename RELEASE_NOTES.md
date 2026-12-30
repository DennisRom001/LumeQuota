# LumeQuota v2.0.0-alpha.2

[Español](#español) · [English](#english)

## Español

**Versión de prueba.** La estable sigue siendo la [1.6.1](https://github.com/DennisRom001/LumeQuota/releases/tag/v1.6.1). LumeQuota 2.0 está reescrita desde cero como programa nativo en Rust con [iced](https://iced.rs), y es 100 % gratuita.

Novedades respecto a la alfa anterior:

- **Límites automáticos de Claude y ChatGPT**, de 5 horas y semanal, con su hora de reinicio. Los dan Claude Code y Codex, instalados en tu equipo; LumeQuota no ve ni guarda tu credencial.
- **Conectar** inicia la sesión en esos programas si aún no la tienes.

También en la 2.0:

- **Píldora con anillos:** cada ícono se rodea con el uso de su ventana de 5 horas, en verde, ámbar o rojo.
- **Límites en la vista principal**, con barra y hora de reinicio. El dinero estimado está solo en el detalle.
- **Claude Code** a partir de sus registros locales: costo estimado de hoy, 7 y 30 días, por modelo, proyecto y sesión.
- **Estimación manual de Cursor** con el porcentaje que copias de tu panel.
- **Ligera y local:** unos 20 MB con el panel cerrado, sin cuenta ni telemetría.

**Lo que necesitas:** [Claude Code](https://code.claude.com/docs/en/setup) para ver los límites de Claude y [Codex](https://developers.openai.com/codex/cli) para los de ChatGPT. Gemini y el costo de ChatGPT todavía no están disponibles.

### Antes de instalar

- **Si tienes la alfa anterior,** ciérrala desde la bandeja antes de instalar esta.
- **Si tienes la 1.6.1 o una anterior, desinstálala primero.** Es otra app con el mismo nombre y no se ha probado instalar una sobre la otra.
- **Windows:** el `.exe` y el `.msi` no llevan certificado comercial, para mantener el proyecto totalmente gratuito. Si aparece SmartScreen, elige **Más información → Ejecutar de todas formas**. Con el **Control inteligente de aplicaciones** (Smart App Control) activado, Windows puede bloquear la app sin opción de permitirla.
- **macOS:** la app no está notarizada por Apple. Ábrela desde **Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente**. Solo se ha comprobado que se instala y arranca.
- **Actualizaciones:** la app avisa de versiones nuevas, pero no descarga ni instala nada por sí sola.

`SHA256SUMS.txt` sirve para comprobar la descarga. Si algo falla, [abre una incidencia](https://github.com/DennisRom001/LumeQuota/issues).

---

## English

**Test version.** The stable one is still [1.6.1](https://github.com/DennisRom001/LumeQuota/releases/tag/v1.6.1). LumeQuota 2.0 is rewritten from scratch as a native Rust program with [iced](https://iced.rs), and it is 100 % free. The interface is currently in Spanish.

New since the previous alpha:

- **Automatic limits for Claude and ChatGPT**, 5-hour and weekly, with their reset time. They come from Claude Code and Codex, installed on your computer; LumeQuota never sees or stores your credentials.
- **Conectar** (Connect) signs you in to those programs if you have not done so yet.

Also in 2.0:

- **Pill with rings:** each icon is surrounded by the use of its 5-hour window, in green, amber or red.
- **Limits in the main view**, with a bar and reset time. Estimated money appears only in the detail.
- **Claude Code** from its local logs: estimated cost for today, 7 and 30 days, by model, project and session.
- **Manual Cursor estimate** from the percentage you copy from your dashboard.
- **Light and local:** about 20 MB with the panel closed, no account and no telemetry.

**What you need:** [Claude Code](https://code.claude.com/docs/en/setup) to see Claude's limits and [Codex](https://developers.openai.com/codex/cli) for ChatGPT's. Gemini and the cost of ChatGPT are not available yet.

### Before you install

- **If you have the previous alpha,** close it from the tray before installing this one.
- **If you have 1.6.1 or older, uninstall it first.** It is a different app with the same name, and installing one over the other has not been tested.
- **Windows:** the `.exe` and `.msi` have no commercial certificate, to keep the project completely free. If SmartScreen appears, choose **More info → Run anyway**. If **Smart App Control** is turned on, Windows can block the app with no way to allow it.
- **macOS:** the app is not notarized by Apple. Open it from **System Settings → Privacy & Security → Open Anyway**. It has only been checked to install and start.
- **Updates:** the app tells you about new versions but never downloads or installs anything on its own.

Use `SHA256SUMS.txt` to check your download. If something fails, please [open an issue](https://github.com/DennisRom001/LumeQuota/issues).
