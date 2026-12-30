<div align="center">

<img src="assets/icons/app/256x256.png" alt="LumeQuota" width="112" />

# LumeQuota

**Un monitor de uso de IA ligero y nativo, en una píldora flotante y en la bandeja del sistema.**

[English](README.md) · **Español**

[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-2e9e6b.svg)](LICENSE)
[![Gratis, siempre](https://img.shields.io/badge/gratis-siempre-2e9e6b.svg)](#gratis-siempre)
[![Plataformas: Windows · macOS · Linux](https://img.shields.io/badge/plataformas-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-2e9e6b.svg)](#estado)
[![CI](https://github.com/DennisRom001/LumeQuota/actions/workflows/ci.yml/badge.svg)](https://github.com/DennisRom001/LumeQuota/actions/workflows/ci.yml)
[![Hecho con Rust e iced](https://img.shields.io/badge/hecho%20con-Rust%20%2B%20iced-2e9e6b.svg)](https://iced.rs)

</div>

<p align="center"><img src="docs/demo.gif" alt="LumeQuota: abrir el panel desde la píldora con los límites de Claude y ChatGPT, ver el detalle de Claude, estirar la ventana a dos columnas y pasar al tema claro" width="720" /></p>

---

Un anillo por proveedor muestra cuánto llevas de la ventana de 5 horas. Haz clic en la píldora para ver tus límites y cuándo se restablecen, y en un proveedor para ver su detalle, con el costo estimado de Claude Code por día, modelo, proyecto y sesión. Los límites los da el propio Claude Code o Codex que ya tienes instalado, con tu sesión: LumeQuota nunca ve tu credencial. Es un único programa nativo escrito desde cero en Rust con [iced](https://iced.rs), sin Chromium, WebView2 ni Node.js.

La demostración usa datos inventados.

## Estado

| Proveedor | Qué muestra hoy |
|---|---|
| **Claude** | Límites de 5 horas y semanal, automáticos, con [Claude Code](https://code.claude.com/docs/en/setup) instalado. Tokens y costo estimado de sus registros locales |
| **Cursor** | Estimación manual a partir del porcentaje que copias de tu panel de Cursor |
| **ChatGPT / Codex** | Límites de 5 horas y semanal, automáticos, con [Codex](https://developers.openai.com/codex/cli) instalado. Todavía sin costo |
| **Gemini** | Todavía no disponible |

| Sistema | Probado |
|---|---|
| **Windows** (x64) | Pruebas automáticas de la interfaz en Windows Server 2025; también abierto en Windows 11 |
| **Linux** (x86-64, X11, Ubuntu 22.04 o posterior) | Pruebas automáticas de la interfaz en Debian 12; instaladores probados en Ubuntu 22.04. En Wayland pasa por XWayland, sin probar |
| **macOS 11+** (universal) | Pruebas automáticas en un Mac Intel: se instala, arranca y pasa las pruebas unitarias. Nadie la ha usado todavía ahí, y no se ha ejecutado en Apple silicon |

## Gratis, siempre

**LumeQuota es y será siempre 100 % gratuito, sin servicios de pago.** Es una regla del proyecto y se aplica a cualquier cambio:

- Sin versiones de pago, suscripciones, anuncios ni funciones bloqueadas.
- Sin servicios de pago para hacerla o distribuirla: ni certificados comerciales de Windows o macOS, ni API de pago.
- Sin pedirte que contrates nada para usarla.

Por eso los instaladores no llevan certificado comercial: es una decisión, no un descuido. En [Instalación](#instalación) está lo que verás la primera vez.

## Memoria

| | Memoria |
|---|---|
| Panel cerrado | **unos 20 MB** |
| Panel abierto | **unos 22 MB** |
| Detalle de un proveedor, estirado a 736x600 | **unos 26 MB** |
| CPU en reposo | **0 %** |
| Procesos hijos | **0** |

Memoria de trabajo medida en Windows Server 2025 con GitHub Actions; en otros equipos variará. El método, las cifras de Linux y los límites conocidos están en [docs/resultados.md](docs/resultados.md).

## Funciones

- **Píldora flotante** con un anillo alrededor de cada ícono que se llena con el uso de la ventana de 5 horas: verde, ámbar desde el 80 % y rojo desde el 95 %. Sin ese dato queda tenue. Arrástrala adonde quieras: se pega a los bordes y recuerda su sitio.
- **Límites** en porcentaje, con su barra y su hora de reinicio. La vista principal no muestra dinero.
- **Costo**, dentro del detalle de cada proveedor: de hoy, 7 días y 30 días, con un gráfico diario.
- **Modelos:** tokens de entrada y salida, y qué parte del gasto es de cada uno.
- **Caché:** aciertos, ahorro estimado y un control para simular otras tasas.
- **Proyectos y sesiones** con su costo, tokens y última actividad.
- **Comparar** cómo se reparte el gasto entre proveedores.
- **Estimación de Cursor:** en qué día del ciclo estás y cómo lo cerrarás a este ritmo.
- **Panel estirable** que pasa a dos columnas cuando hay espacio.
- **Temas claro, oscuro y del sistema**, y menú en la bandeja.

## De dónde salen los límites

- **Claude:** LumeQuota abre tu Claude Code en segundo plano, le pregunta el uso y lo cierra. No envía mensajes a ningún modelo ni gasta tu cuota.
- **ChatGPT / Codex:** hace lo mismo con `codex app-server`, la interfaz que OpenAI ofrece para integrarlo en otros programas.
- Pregunta al iniciar, cada 5 minutos y al pulsar **Actualizar**. Si un porcentaje no se conoce, lo dice; nunca lo inventa.
- **Conectar** inicia la sesión en el programa oficial. El de Claude se abre en su propia ventana, y ahí se pega el código si el navegador da uno. [Anthropic no permite](https://code.claude.com/docs/en/legal-and-compliance) que otras apps ofrezcan ese inicio de sesión ni guarden la credencial, así que LumeQuota no lo hace.
- Claude Code no documenta esta consulta de uso, así que una actualización suya podría cambiarla.

## De dónde sale el costo de Claude

- LumeQuota lee `~/.claude/projects`, o `projects` dentro de `CLAUDE_CONFIG_DIR` si la tienes definida. Lee al iniciar, al abrir el panel y al pulsar **Actualizar**; después de la primera vez, solo lo nuevo.
- Las entradas repetidas cuentan una vez, y los subagentes suman en su sesión.
- El costo es una **estimación** con los [precios públicos de la API de Anthropic](https://platform.claude.com/docs/en/about-claude/pricing), **no tu factura**. Si tienes una suscripción, es lo que habría costado ese mismo uso por la API.
- Un modelo sin precio conocido suma sus tokens y aparece como **sin precio**.
- Los límites no salen de esos registros: mira el apartado siguiente.
- Solo cuenta el uso de Claude Code en este equipo, no el de claude.ai ni el de otros dispositivos.

## Cómo funciona

- La píldora y el panel son dos ventanas del mismo proceso. [iced](https://iced.rs) las dibuja con la CPU, sin abrir un contexto de GPU.
- Los registros se leen y las actualizaciones se buscan en segundo plano, así que la interfaz nunca las espera. Sin nada que hacer, la app duerme.
- Solo carga las tipografías incluidas, no las que tengas instaladas.
- El ícono de la bandeja usa lo propio de cada sistema: el área de notificación en Windows, la barra de menús en macOS y D-Bus en Linux.

## Instalación

Descarga la [última versión](https://github.com/DennisRom001/LumeQuota/releases/latest). Si tienes la 1.6.1 o una anterior, desinstálala primero: es otra app con el mismo nombre.

| Sistema | Archivo |
|---|---|
| **Windows 10/11** (x64) | `LumeQuota_x.y.z_x64-setup.exe` o `LumeQuota_x.y.z_x64_en-US.msi` |
| **macOS 11+** (Apple silicon e Intel) | `LumeQuota_x.y.z_universal.dmg` |
| **Linux** (x86-64, Ubuntu 22.04 o posterior) | `LumeQuota_x.y.z_amd64.AppImage` o `.deb` |

LumeQuota no lleva certificado comercial de firma de código, para que el proyecto siga siendo [totalmente gratuito](#gratis-siempre). Por eso Windows y macOS avisan la primera vez.

**Windows.** Si aparece SmartScreen, elige **Más información → Ejecutar de todas formas**. Con el **Control inteligente de aplicaciones** (Smart App Control) activado, Windows puede bloquear la app sin opción de permitirla.

**macOS.** Arrastra LumeQuota a Aplicaciones e intenta abrirla una vez. Después ve a **Ajustes del Sistema → Privacidad y seguridad** y pulsa **Abrir igualmente**, o ejecuta una vez:

```bash
xattr -dr com.apple.quarantine /Applications/LumeQuota.app
```

**Linux.** Ejecuta la AppImage:

```bash
chmod +x LumeQuota_*_amd64.AppImage && ./LumeQuota_*_amd64.AppImage
```

o instala el paquete:

```bash
sudo apt install ./LumeQuota_*_amd64.deb
```

Cada versión incluye `SHA256SUMS.txt` para comprobar la descarga. En Windows, compárala con `Get-FileHash <archivo>`; en Linux, ejecuta `sha256sum -c SHA256SUMS.txt --ignore-missing`.

## Actualizaciones

LumeQuota consulta GitHub Releases al abrirse y avisa si hay una versión estable más nueva. No avisa de las pre-releases, y no descarga nada hasta que pulsas **Actualizar ahora** en **Ajustes**. Entonces:

1. Descarga el instalador de tu sistema y muestra el avance.
2. Comprueba su firma con la llave pública del proyecto, incluida en la app (`firma/lumequota.key.pub`). Si no es válida, no se instala ni se guarda.
3. Se cierra, instala la versión nueva y vuelve a abrirse. Con el `.msi`, Windows muestra su asistente y pide permiso de administrador.

Funciona con el `.exe`, el `.msi`, la AppImage y la app de macOS dentro de Aplicaciones, desde la 2.0.1. Con el `.deb` o una copia suelta, o si algo impide instalarla, abre la página de descarga. Esa firma no es un certificado de Windows.

## Uso

| Acción | Resultado |
|---|---|
| Clic en la píldora | Abre o cierra el panel |
| Arrastrar la píldora | La mueve |
| Clic en un proveedor | Muestra su detalle |
| Íconos de la cabecera del panel | Comparar · proyectos · ajustes |
| Arrastrar un borde o esquina del panel | Cambia su tamaño |
| Menú del ícono de la bandeja | Muestra u oculta el panel y la píldora, o sale |

`lumequota --ejemplo` abre la app con datos inventados y no lee tus registros.

## Privacidad

- **Solo local.** Sin cuenta, sin telemetría y sin servidor.
- De los registros toma tokens, modelo, fecha, carpeta y título de la sesión. No guarda ni muestra el texto de tus conversaciones.
- **Nunca toca tus credenciales.** Las guardan Claude Code y Codex en tu equipo; LumeQuota no las lee, no las copia ni las pide.
- LumeQuota solo se conecta a GitHub Releases, para buscar actualizaciones y, si lo pides, descargarlas. La búsqueda se desactiva en **Ajustes**. Claude Code y Codex consultan tus límites a Anthropic y OpenAI por su cuenta.
- Cursor: sin acceso a tu sesión, scraping ni métodos ocultos.

## Compilar desde el código

Necesitas [Rust](https://rustup.rs/) estable, 1.92 o superior. En Linux también hacen falta los archivos de desarrollo de OpenSSL.

```bash
git clone https://github.com/DennisRom001/LumeQuota.git
cd LumeQuota
cargo run --release
```

| Orden | Qué hace |
|---|---|
| `cargo run --release -- --ejemplo` | Abre la app con datos inventados |
| `cargo test` | Ejecuta las pruebas |
| `cargo clippy --all-targets` | Revisa el código |
| `scripts/dk.sh <orden>` | Ejecuta una orden en la imagen de desarrollo de Docker (`docker build -t lumequota-dev scripts`) |
| `scripts/empaquetar.sh` | Crea los instaladores de este sistema en `target/packager/` (requiere `cargo install cargo-packager --version 0.11.8 --locked` y haber compilado en release) |
| `scripts/verificar.sh` | Formato, pruebas, clippy para los tres sistemas y licencias, en Docker |

Para publicar una versión, pon el número en `Cargo.toml`, escribe `RELEASE_NOTES.md` y sube una etiqueta igual, como `v2.0.0`. GitHub Actions compila, prueba, firma y publica; las etiquetas con `-alpha`, `-beta` o `-rc` salen como pre-release.

| Ruta | Contenido |
|---|---|
| `src/cuotas.rs` | Límites e inicio de sesión con Claude Code y Codex |
| `src/actualizaciones.rs`, `src/instalador.rs` | Búsqueda, descarga, firma e instalación de versiones nuevas |
| `src/registros.rs`, `src/precios.rs` | Lectura de los registros de Claude Code y precios públicos |
| `src/datos.rs`, `src/modelo.rs`, `src/estimacion.rs` | Gasto, proveedores y ciclo de Cursor |
| `src/app.rs` | Ventanas, bandeja y preferencias |
| `src/pildora.rs`, `src/panel.rs` y las demás vistas | Interfaz |
| `src/plataforma/`, `src/bandeja.rs` | Lo específico de cada sistema |

## Licencia

[MIT](LICENSE) © 2026 DennisRom001. Tipografías [Inter](https://rsms.me/inter/) y [JetBrains Mono](https://www.jetbrains.com/lp/mono/) (OFL 1.1; sus textos están en `assets/fonts/`).

LumeQuota es un proyecto independiente. No está afiliado, patrocinado ni respaldado por Anthropic (Claude), OpenAI (ChatGPT/Codex), Google (Gemini) ni Anysphere (Cursor). Todas las marcas pertenecen a sus respectivos propietarios.
