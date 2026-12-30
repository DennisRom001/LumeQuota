# LumeQuota v2.0.0-alpha.1

[Español](#español) · [English](#english)

## Español

Primera versión de prueba de LumeQuota 2.0, reescrita desde cero como programa nativo en Rust con [iced](https://iced.rs). **Es una alfa:** si quieres la versión estable, sigue siendo la [1.6.1](https://github.com/DennisRom001/LumeQuota/releases/tag/v1.6.1).

- **Uso real de Claude Code** a partir de sus registros locales: costo estimado de hoy, 7 y 30 días, por modelo, proyecto y sesión.
- **Estimación manual de Cursor** con el porcentaje que copias de tu panel.
- **Ligera:** unos 20 MB con el panel cerrado y 0 % de CPU en reposo, medidos en Windows Server.
- **Local:** sin cuenta ni telemetría.

ChatGPT/Codex y Gemini todavía no están disponibles.

### Antes de instalar

- **Si tienes la 1.6.1, desinstálala primero.** Las dos se llaman igual y no se ha probado instalar una sobre la otra. Para volver, desinstala esta e instala la 1.6.1.
- **Windows:** el `.exe` y el `.msi` no llevan certificado comercial de firma de código. Si aparece SmartScreen, elige **Más información → Ejecutar de todas formas**. Con el **Control inteligente de aplicaciones** (Smart App Control) activado, Windows puede bloquear la app sin opción de permitirla.
- **macOS:** la app no está notarizada por Apple. Ábrela desde **Ajustes del Sistema → Privacidad y seguridad → Abrir igualmente**. Solo se ha comprobado que se instala y arranca; nadie la ha usado todavía ahí.
- **Avisos de versión:** la app compara con la última versión estable, así que no te avisará de otras alfas. No descarga ni instala nada por sí sola.

`SHA256SUMS.txt` sirve para comprobar la descarga. Si algo falla, [abre una incidencia](https://github.com/DennisRom001/LumeQuota/issues).

---

## English

First test version of LumeQuota 2.0, rewritten from scratch as a native Rust program with [iced](https://iced.rs). **This is an alpha:** the stable version is still [1.6.1](https://github.com/DennisRom001/LumeQuota/releases/tag/v1.6.1). The interface is currently in Spanish.

- **Real Claude Code usage** from its local logs: estimated cost for today, 7 and 30 days, by model, project and session.
- **Manual Cursor estimate** from the percentage you copy from your dashboard.
- **Light:** about 20 MB with the panel closed and 0 % CPU when idle, measured on Windows Server.
- **Local:** no account and no telemetry.

ChatGPT/Codex and Gemini are not available yet.

### Before you install

- **If you have 1.6.1, uninstall it first.** Both share the same name, and installing one over the other has not been tested. To go back, uninstall this one and install 1.6.1.
- **Windows:** the `.exe` and `.msi` have no commercial code-signing certificate. If SmartScreen appears, choose **More info → Run anyway**. If **Smart App Control** is turned on, Windows can block the app with no way to allow it.
- **macOS:** the app is not notarized by Apple. Open it from **System Settings → Privacy & Security → Open Anyway**. It has only been checked to install and start; nobody has used it there yet.
- **Update notices:** the app compares itself with the latest stable version, so it will not tell you about other alphas. It never downloads or installs anything on its own.

Use `SHA256SUMS.txt` to check your download. If something fails, please [open an issue](https://github.com/DennisRom001/LumeQuota/issues).
