# Medidas, riesgos y límites

## Consumo en Linux

Contenedor Debian 12 con Xvfb, openbox y picom; binario `release` de 7,7 MB.
Cada fila promedia 10 s en reposo. **No son cifras de Windows ni de macOS.**

| Estado | RSS | CPU |
| --- | --- | --- |
| Panel cerrado | 18,7 MB | 0,0 % |
| Panel abierto | 20,2 MB | 0,0 % |
| Cerrado tras varios usos | 19,8 MB | 0,0 % |

Incluye la búsqueda de versiones al abrir, que carga OpenSSL: antes de añadirla
eran 11,3, 12,8 y 12,3 MB. Siete hilos, ningún proceso hijo. Se repite con `scripts/medir-linux.sh`.

## Consumo en Windows

Windows Server 2025 en GitHub Actions, 1024x768, sin escalado. Memoria de
trabajo tras 10 s en reposo, CPU 0,0 % y ningún proceso hijo en todos los casos.
**No es Windows 11 ni un equipo de escritorio real.**

| Estado | Memoria |
| --- | --- |
| Panel cerrado | 19,6–20,4 MB |
| Panel abierto | 22,0–22,7 MB |
| Ajustes abierto | 22,3–23,2 MB |
| Detalle, estirado a 736x600 | 25,3–26,2 MB |
| Tras cerrar y arrastrar | 21,1–22,0 MB |
| Con 60 MB de registros, cerrado | 19,9 MB |
| Con 60 MB de registros, detalle | 22,3 MB |

Incluye la búsqueda de versiones al abrir; antes de añadirla eran unos 5 MB
menos.

La píldora aparece en 0,1 s; el primer arranque en frío tardó 2,1 s.

## Lectura de los registros de Claude

Se comprobó con registros reales: el costo de cada uno de 29
días coincide al centavo con un cálculo independiente, y la fórmula, con el costo que
anota el propio Claude Code. La primera lectura tardó 5,2 s en Docker sobre una
carpeta de Windows; las siguientes solo leen lo nuevo (0,2 s). El pico de memoria fue
de 24 MB y en reposo quedó en 17–18 MB, en Linux y sin la búsqueda de versiones.

## Riesgos

- **Transparencia en Windows: resuelta en Server 2025.** La ventana transparente
  de iced muestra las esquinas limpias. Se comparó con una ventana Win32 por
  capas (`UpdateLayeredWindow`), que gastaba unos 4 MB menos con el panel
  cerrado, y se eliminó para no mantener dos. En Windows 11
  también se ven limpias, comprobado a ojo en capturas. El panel también lo
  redondea iced, porque Windows no aplicó ahí su propio redondeo.
- **macOS:** el CI comprueba que la app se instala y arranca en un Mac Intel. El
  recorte con `cornerRadius` y el uso con ratón siguen sin probarse.
- **Linux:** funciona en X11. En Wayland depende de XWayland; sin probar.
- **Ejecutor:** `Runtime::new()` crea un hilo por núcleo; se usa uno propio con
  un solo hilo de trabajo.
- **Fuentes del sistema:** iced las indexa al arrancar, así que su base se
  sustituye por otra solo con las incrustadas. El módulo SVG de `iced_tiny_skia`
  las indexa **otra vez por cada ventana**: con 1919 fuentes, abrir el panel
  cuesta unos 80 ms de CPU en vez de 20 ms. Si se nota en Windows, dibujar los
  íconos como trazados de `canvas` lo evita.
- **Arrastre en Windows:** winit descarta los movimientos que no cambian la
  posición relativa a la ventana, así que el último paso podía perderse. La
  píldora toma la posición final del cursor al soltar.

## Límites conocidos

- La simulación de caché supone que el ahorro crece en proporción a los aciertos.
- Los precios están escritos en `src/precios.rs` (página oficial, 29-12-2026) y no se
  actualizan solos. Un modelo sin precio conocido suma tokens, pero no costo.
- Claude Code puede borrar o cambiar de formato sus registros; lo que no se entiende
  se omite.
- Una sesión sin título propio aparece como «Sin título»: no se leen los mensajes.
- En macOS winit no permite estirar desde las zonas propias: queda el borde
  nativo de la ventana. Sin probar.
- En Linux el `.deb` usa el OpenSSL 3 del sistema; la AppImage lleva el suyo.
- Con monitores de distinta escala, la conversión entre puntos y píxeles puede
  desplazar ventanas al cruzar de uno a otro. Sin probar.
- En Windows, la píldora puede salir en Alt+Tab. Sin comprobar.
- La preferencia «Sistema» sigue los cambios de tema en vivo; probado solo el
  valor inicial.
- El ejecutable no lleva certificado de firma de código de Windows ni notarización
  de Apple, por la regla de no usar servicios de pago (ver README).
- Los límites de Claude salen de la orden de control `get_usage` de Claude Code (probada
  con la 2.1.325), que no está documentada y puede cambiar. Los de ChatGPT, de
  `codex app-server` (esquema de la 0.172.0), marcado como experimental en su ayuda.
- Cada consulta abre ese programa unos segundos, cada 5 minutos: durante ese rato hay
  procesos hijos y más memoria en uso. Las medidas son sin consulta en marcha.
- Iniciar sesión en Claude desde macOS o Linux abre una terminal. En macOS está sin probar.
- Un MSI solo admite versiones numéricas: el de una alfa figura en Windows como 2.0.0.

## Dependencias

`cargo deny` rechaza GPL, AGPL, wgpu, wry, tauri, webview2 y gtk en Windows,
macOS (Intel y Apple) y Linux. `self_cell` declara `Apache-2.0 OR GPL-2.0-only`;
se usa bajo Apache-2.0.
