<div align="center">

<img src="assets/icons/bandeja.svg" alt="LumeQuota" width="112" />

# LumeQuota

**Un monitor de uso de IA ligero y nativo, en una píldora flotante y en la bandeja del sistema.**

[English](README.md) · **Español**

[![Licencia: MIT](https://img.shields.io/badge/licencia-MIT-2e9e6b.svg)](LICENSE)
[![Estado: alfa](https://img.shields.io/badge/estado-alfa-d9a441.svg)](#estado)
[![Plataformas: Windows · macOS · Linux](https://img.shields.io/badge/plataformas-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-2e9e6b.svg)](#estado)
[![CI](https://github.com/DennisRom001/LumeQuota/actions/workflows/ci.yml/badge.svg)](https://github.com/DennisRom001/LumeQuota/actions/workflows/ci.yml)
[![Hecho con Rust e iced](https://img.shields.io/badge/hecho%20con-Rust%20%2B%20iced-2e9e6b.svg)](https://iced.rs)

</div>

<p align="center"><img src="docs/demo.gif" alt="LumeQuota: abrir el panel desde la píldora, ver el costo de Claude, estirar la ventana a dos columnas y pasar al tema claro" width="720" /></p>

---

Haz clic en la píldora y mira cuánto te cuestan tus herramientas de IA: hoy, en 7 días y en 30, por modelo, proyecto y sesión. LumeQuota lee los registros que Claude Code ya guarda en tu equipo, así que no hay que iniciar sesión en nada. Es un único programa nativo escrito desde cero en Rust con [iced](https://iced.rs), sin Chromium, WebView2 ni Node.js.

La demostración usa datos inventados.

## Estado

LumeQuota está en fase alfa.

| Proveedor | Qué muestra hoy |
|---|---|
| **Claude** | Uso real según los registros locales de Claude Code, con costo estimado |
| **Cursor** | Estimación manual a partir del porcentaje que copias de tu panel de Cursor |
| **ChatGPT / Codex** | Todavía no disponible |
| **Gemini** | Todavía no disponible |

| Sistema | Probado |
|---|---|
| **Windows** (x64) | Pruebas automáticas de la interfaz en Windows Server 2025; también abierto en Windows 11 |
| **Linux** (x86-64, X11) | Pruebas automáticas de la interfaz en Debian 12. En Wayland pasa por XWayland, sin probar |
| **macOS** (Apple silicon) | Compila y pasa las pruebas unitarias; la app nunca se ha ejecutado ahí |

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

- **Píldora flotante** con un ícono y un punto de estado por proveedor. Arrástrala adonde quieras: se pega a los bordes y recuerda su sitio.
- **Costo** de hoy, 7 días y 30 días, con un gráfico diario.
- **Modelos:** tokens de entrada y salida, y qué parte del gasto es de cada uno.
- **Caché:** aciertos, ahorro estimado y un control para simular otras tasas.
- **Proyectos y sesiones** con su costo, tokens y última actividad.
- **Comparar** cómo se reparte el gasto entre proveedores.
- **Estimación de Cursor:** en qué día del ciclo estás y cómo lo cerrarás a este ritmo.
- **Panel estirable** que pasa a dos columnas cuando hay espacio.
- **Temas claro, oscuro y del sistema**, y menú en la bandeja.

## De dónde salen las cifras de Claude

- LumeQuota lee `~/.claude/projects`, o `projects` dentro de `CLAUDE_CONFIG_DIR` si la tienes definida. Lee al iniciar, al abrir el panel y al pulsar **Actualizar**; después de la primera vez, solo lo nuevo.
- Las entradas repetidas cuentan una vez, y los subagentes suman en su sesión.
- El costo es una **estimación** con los [precios públicos de la API de Anthropic](https://platform.claude.com/docs/en/about-claude/pricing), **no tu factura**. Si tienes una suscripción, es lo que habría costado ese mismo uso por la API.
- Un modelo sin precio conocido suma sus tokens y aparece como **sin precio**.
- Los límites de 5 horas y semanal no están en esos registros, así que LumeQuota no los muestra.
- Solo cuenta el uso de Claude Code en este equipo, no el de claude.ai ni el de otros dispositivos.

## Cómo funciona

- La píldora y el panel son dos ventanas del mismo proceso. [iced](https://iced.rs) las dibuja con la CPU, sin abrir un contexto de GPU.
- Los registros se leen y las actualizaciones se buscan en segundo plano, así que la interfaz nunca las espera. Sin nada que hacer, la app duerme.
- Solo carga las tipografías incluidas, no las que tengas instaladas.
- El ícono de la bandeja usa lo propio de cada sistema: el área de notificación en Windows, la barra de menús en macOS y D-Bus en Linux.

## Instalación

Esta versión todavía no tiene instalador. La [última publicada](https://github.com/DennisRom001/LumeQuota/releases/latest) es la 1.6.1, una app anterior y distinta.

Para probar la versión nativa:

- **Compílala** con los pasos de [más abajo](#compilar-desde-el-código), o
- **Descarga una compilación de prueba** con tu sesión de GitHub iniciada: abre la última ejecución correcta en [Actions](https://github.com/DennisRom001/LumeQuota/actions/workflows/ci.yml) y baja `lumequota-windows-x64`, `lumequota-linux-x64` o `lumequota-macos-arm64`. Se conservan 14 días.

Las compilaciones de prueba no están firmadas. En Windows, si aparece SmartScreen, elige **Más información → Ejecutar de todas formas**. Con **Smart App Control** activado, Windows puede bloquear la app sin opción de permitirla. En Linux hace falta OpenSSL 3 (`libssl.so.3`).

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
- De los registros toma tokens, modelo, fecha, carpeta y título de la sesión. No guarda ni muestra el texto de tus conversaciones, y nunca toca credenciales.
- La única conexión es la búsqueda de actualizaciones en GitHub Releases. Se desactiva en **Ajustes**. Avisa de que hay una versión nueva; nunca descarga ni instala nada.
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
| `scripts/verificar.sh` | Formato, pruebas, clippy para los tres sistemas y licencias, en Docker |

| Ruta | Contenido |
|---|---|
| `src/registros.rs`, `src/precios.rs` | Lectura de los registros de Claude Code y precios públicos |
| `src/datos.rs`, `src/modelo.rs`, `src/estimacion.rs` | Gasto, proveedores y ciclo de Cursor |
| `src/app.rs` | Ventanas, bandeja y preferencias |
| `src/pildora.rs`, `src/panel.rs` y las demás vistas | Interfaz |
| `src/plataforma/`, `src/bandeja.rs` | Lo específico de cada sistema |

## Licencia

[MIT](LICENSE) © 2026 DennisRom001. Tipografías [Inter](https://rsms.me/inter/) y [JetBrains Mono](https://www.jetbrains.com/lp/mono/) (OFL 1.1; sus textos están en `assets/fonts/`).

LumeQuota es un proyecto independiente. No está afiliado, patrocinado ni respaldado por Anthropic (Claude), OpenAI (ChatGPT/Codex), Google (Gemini) ni Anysphere (Cursor). Todas las marcas pertenecen a sus respectivos propietarios.
