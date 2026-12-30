# LumeQuota 2

Monitor ligero de uso de IA para la bandeja del sistema: una píldora flotante y un
panel nativos, escritos desde cero en Rust con [iced](https://iced.rs) y dibujados
por CPU. Sin Chromium, WebView2 ni Node.js.

**Versión alfa.** De momento lee el uso real de Claude Code; ChatGPT/Codex y Gemini
todavía no están disponibles, y Cursor es una estimación manual.

<img src="docs/capturas/oscuro.png" width="345" alt="Panel con el tema oscuro"> <img src="docs/capturas/claro.png" width="345" alt="Panel con el tema claro">

![Detalle de Claude en dos columnas](docs/capturas/detalle.png)

Las capturas usan registros inventados.

## Qué muestra

- **Claude:** costo por día, modelos, caché, proyectos y sesiones de los últimos 30
  días. Sale de los registros que Claude Code guarda en `~/.claude/projects` (o en
  `CLAUDE_CONFIG_DIR`). El costo es una **estimación** con los precios públicos de
  la API, no una factura, y esos registros no incluyen los límites de 5 h ni semanal.
- **Cursor:** ritmo del ciclo a partir del porcentaje que copia el usuario de su
  panel. No lee su sesión ni llama a Cursor.

## Uso

- Clic en la píldora: abre o cierra el panel. Arrastrarla la mueve y se pega a los
  bordes; recuerda su posición.
- El panel se estira desde cualquier borde o esquina y recuerda su tamaño; con 640
  puntos de ancho pasa a dos columnas. Al abrirlo se leen los registros nuevos.
- Clic en un proveedor: su detalle. En la cabecera: Comparar, Proyectos y Ajustes.
- Bandeja: mostrar u ocultar panel y píldora, y salir.
- `lumequota --ejemplo` abre la app con datos inventados y no lee nada.

## Privacidad

De los registros solo se toman tokens, modelo, fecha, carpeta y título de cada
sesión, nunca el texto de las conversaciones ni credenciales. Todo se queda en el
equipo, sin telemetría. La única conexión es a GitHub Releases, para saber si hay una
versión nueva; se puede desactivar, y avisa sin descargar ni instalar nada.

## Desarrollo

Requiere Rust 1.92 o superior. Todo se puede ejecutar en Docker con
`scripts/dk.sh <orden>`; `scripts/verificar.sh` reúne formato, pruebas, clippy
para los tres sistemas y licencias.

| Archivo | Contenido |
| --- | --- |
| `src/registros.rs`, `precios.rs` | Lectura de los registros de Claude Code y precios públicos |
| `src/modelo.rs`, `datos.rs`, `estimacion.rs`, `gesto.rs`, `pantalla.rs` | Lógica pura: cuotas, gasto, ciclo de Cursor, arrastre y bordes |
| `src/app.rs` | Coordina ventanas, bandeja y preferencias |
| `src/pildora.rs`, `panel.rs`, `ajustes.rs`, `detalle.rs`, `proyectos.rs`, `comparar.rs`, `componentes.rs`, `tema.rs` | Interfaz en iced |
| `src/actualizaciones.rs`, `enlaces.rs` | Consulta de `latest.json` y páginas que abre |
| `src/plataforma/`, `bandeja.rs` | Lo específico de cada sistema |

Resultados y límites conocidos: [docs/resultados.md](docs/resultados.md).

## Licencia

[MIT](LICENSE) © 2026 DennisRom001. Inter y JetBrains Mono se distribuyen bajo
la SIL Open Font License 1.1; sus textos están en `assets/fonts/`. Ambas están
recortadas a los caracteres latinos.

LumeQuota es un proyecto independiente. No está afiliado, patrocinado ni respaldado
por Anthropic (Claude), OpenAI (ChatGPT/Codex), Google (Gemini) ni Anysphere (Cursor).
Todas las marcas pertenecen a sus respectivos propietarios.
