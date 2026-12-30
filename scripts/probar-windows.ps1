# Arranca la app en Windows en ambos temas, captura el escritorio sobre un
# fondo de color, prueba el arrastre y mide memoria y CPU en reposo.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Salida)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Win -Name Raton -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, System.UIntPtr e);
'@
New-Item -ItemType Directory -Force $Salida | Out-Null
$Exe = (Resolve-Path $Exe).Path
$env:APPDATA = (New-Item -ItemType Directory -Force "$env:TEMP\lumequota-prueba").FullName

$fondo = New-Object Windows.Forms.Form -Property @{
    FormBorderStyle = 'None'; WindowState = 'Maximized'; ShowInTaskbar = $false
    BackColor = [Drawing.Color]::FromArgb(76, 106, 146)
}
$fondo.Show()
function Esperar([double]$s) {
    $fin = (Get-Date).AddSeconds($s)
    while ((Get-Date) -lt $fin) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 30 }
}
function Capturar([string]$nombre) {
    $r = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $b = New-Object Drawing.Bitmap $r.Width, $r.Height
    $g = [Drawing.Graphics]::FromImage($b)
    $g.CopyFromScreen($r.Location, [Drawing.Point]::Empty, $r.Size)
    $b.Save((Join-Path (Resolve-Path $Salida) "$nombre.png"))
    $g.Dispose(); $b.Dispose()
}
function Medir($p, [string]$nombre) {
    $p.Refresh(); $antes = $p.TotalProcessorTime.TotalSeconds
    Esperar 10
    $p.Refresh(); $cpu = ($p.TotalProcessorTime.TotalSeconds - $antes) / 10 * 100
    $hijos = @(Get-CimInstance Win32_Process -Filter "ParentProcessId=$($p.Id)").Count
    '{0,-24} trabajo {1:N1} MB  privada {2:N1} MB  CPU {3:N2} %  hijos {4}' -f `
        $nombre, ($p.WorkingSet64 / 1MB), ($p.PrivateMemorySize64 / 1MB), $cpu, $hijos
}
$area = [Windows.Forms.Screen]::PrimaryScreen.WorkingArea
function Pixel([int]$x, [int]$y) {
    $b = New-Object Drawing.Bitmap 1, 1
    $g = [Drawing.Graphics]::FromImage($b)
    $g.CopyFromScreen($x, $y, 0, 0, $b.Size)
    $c = $b.GetPixel(0, 0); $g.Dispose(); $b.Dispose(); $c
}
function EsFondo($c) { $c.R -eq 76 -and $c.G -eq 106 -and $c.B -eq 146 }
function Boton([uint32]$f) { [Win.Raton]::mouse_event($f, 0, 0, 0, [UIntPtr]::Zero) }
function Ir([int]$x, [int]$y) { [Win.Raton]::SetCursorPos($x, $y) | Out-Null }

# Botón y movimiento van por la misma cola de entrada y conservan su orden;
# SetCursorPos podría adelantarse a la pulsación.
function Mover([int]$x, [int]$y) {
    $r = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    $nx = [Math]::Ceiling($x * 65536 / $r.Width); $ny = [Math]::Ceiling($y * 65536 / $r.Height)
    [Win.Raton]::mouse_event(0x8001, $nx, $ny, 0, [UIntPtr]::Zero)
}
# Sin pausa entre pulsar y mover, como un tirón rápido.
function Arrastrar([int]$sentido) {
    $desde = if ($sentido -eq 1) { 0 } else { 20 }
    $paso = { param($n) Mover ($px + 77 - $n * 20) ($py + 19 + $n * 15) }
    & $paso $desde; Esperar 0.2
    Boton 2
    foreach ($i in 1..20) { & $paso ($desde + $sentido * $i); Esperar 0.03 }
    Boton 4; Esperar 0.5
}
$script:fallos = @()
$script:intentos = 0

# La píldora empieza arriba a la derecha: 154x38 con margen de 8.
$px = $area.Right - 162; $py = $area.Top + 8
$conf = "$env:APPDATA\LumeQuota\preferencias.conf"
# El primer arranque es en frío. Nadie toca el ratón
# hasta haber medido cuándo aparece la píldora.
$informe = foreach ($caso in 'claro-frio', 'oscuro') {
    Remove-Item $conf -ErrorAction SilentlyContinue
    if ($caso -eq 'oscuro') {
        New-Item -ItemType Directory -Force (Split-Path $conf) | Out-Null
        [IO.File]::WriteAllText($conf, "tema=oscuro`n")
    }
    Ir 300 500
    $reloj = [Diagnostics.Stopwatch]::StartNew()
    $p = Start-Process $Exe -ArgumentList '--ejemplo' -PassThru
    while ((EsFondo (Pixel ($px + 77) ($py + 5))) -and $reloj.Elapsed.TotalSeconds -lt 60) { Esperar 0.05 }
    '{0}: visible a los {1:N2} s' -f $caso, $reloj.Elapsed.TotalSeconds
    if (EsFondo (Pixel ($px + 77) ($py + 5))) { Capturar "$caso-sin-pildora"; throw "${caso}: la píldora no apareció en 60 s" }
    if ($p.HasExited) { throw "$caso terminó con código $($p.ExitCode)" }
    Esperar 2
    Capturar "$caso-1-pildora"
    '{0}: esquina transparente: {1}' -f $caso, (EsFondo (Pixel $px $py))
    Medir $p "$caso, cerrado"

    Ir ($px + 77) ($py + 19); Boton 2; Boton 4; Esperar 2
    Capturar "$caso-2-panel"
    Medir $p "$caso, abierto"
    # Ajustes: ícono a la derecha de la cabecera. Ya consultó la versión.
    Ir ($px + 125) ($py + 76); Boton 2; Boton 4; Esperar 1
    Capturar "$caso-4-ajustes"
    Medir $p "$caso, ajustes"
    Ir ($px + 77) ($py + 19)
    Boton 2; Boton 4; Esperar 1

    # Estirar por la esquina inferior izquierda y ver un detalle en dos columnas.
    $x0 = $px - 182; $y0 = $py + 46
    Ir ($px + 77) ($py + 19); Boton 2; Boton 4; Esperar 1
    Mover ($x0 + 3) ($y0 + 523); Esperar 0.2; Boton 2; Esperar 0.3
    foreach ($i in 1..20) { Mover ($x0 + 3 - $i * 20) ($y0 + 523 + [int]($i * 3.7)); Esperar 0.03 }
    Boton 4; Esperar 1
    Capturar "$caso-5-ancho"
    foreach ($e in ($x0 - 400), ($px + 153)) {
        foreach ($f in $y0, ($y0 + 599)) {
            if (-not (EsFondo (Pixel $e $f))) { $script:fallos += "${caso}: esquina $e,$f sin redondear" }
        }
    }
    Mover ($x0 - 300) ($y0 + 96); Boton 2; Boton 4; Esperar 1
    Capturar "$caso-6-detalle"
    Medir $p "$caso, detalle"
    Ir ($px + 77) ($py + 19); Boton 2; Boton 4; Esperar 1
    $tamano = (Get-Content $conf) -match '^(ancho|alto)=' -join ' '
    if ($tamano -ne 'ancho=736 alto=600') { $script:fallos += "${caso}: tamaño $tamano" }

    # Ida y vuelta: al volver, el imán la deja justo en el punto de partida.
    # El fallo que vigila era ocasional: hacen falta muchos intentos.
    foreach ($vuelta in 1..12) {
        $script:intentos += 2
        foreach ($sentido in 1, -1) {
            Arrastrar $sentido
            $guardado = (Get-Content $conf) -join ' '
            $esperado = if ($sentido -eq 1) { "x=$($px - 400) y=$($py + 300)" } else { "x=$px y=$py" }
            if (-not $guardado.EndsWith($esperado)) {
                $script:fallos += "${caso}, vuelta $vuelta, sentido ${sentido}: se esperaba $esperado y quedó $guardado"
            }
        }
    }
    Arrastrar 1
    Capturar "$caso-3-arrastrada"
    Medir $p "$caso, final"
    Stop-Process -Id $p.Id -Force
    Esperar 1
}
# Uso real, con unos 60 MB de registros inventados.
$env:CLAUDE_CONFIG_DIR = "$env:TEMP\lumequota-registros"
$carpeta = (New-Item -ItemType Directory -Force "$env:CLAUDE_CONFIG_DIR\projects\C--demo-tienda-web").FullName
$f = New-Object IO.StreamWriter "$carpeta\s1.jsonl"
$relleno = 'x' * 30000
$f.WriteLine('{"type":"custom-title","customTitle":"Corregir el total del carrito","sessionId":"s1"}')
foreach ($i in 0..1999) {
    $t = [DateTime]::UtcNow.AddMinutes(-20 * (1999 - $i)).ToString('yyyy-MM-ddTHH:mm:ss.fffZ')
    $f.WriteLine('{"type":"assistant","timestamp":"' + $t + '","cwd":"C:\\demo\\tienda-web","requestId":"r' + $i +
        '","message":{"id":"m' + $i + '","model":"claude-opus-5-6","content":[{"type":"text","text":"' + $relleno +
        '"}],"usage":{"input_tokens":900,"cache_read_input_tokens":40000,"cache_creation_input_tokens":2100,"output_tokens":700}}}')
}
$f.Close()
[IO.File]::WriteAllText($conf, "tema=oscuro`n")
# Un Claude Code falso, instalado como lo deja npm: un .cmd que llama a Node.
$falso = (New-Item -ItemType Directory -Force "$env:TEMP\lumequota-falso").FullName
[IO.File]::WriteAllText("$falso\claude.cmd", "@node `"%~dp0claude.js`" %*`r`n")
[IO.File]::WriteAllText("$falso\claude.js", @'
const en = h => new Date(Date.now() + h * 36e5).toISOString();
require('readline').createInterface({ input: process.stdin }).on('line', l => {
  if (JSON.parse(l).request.subtype !== 'get_usage') return;
  console.log(JSON.stringify({ type: 'control_response', response: { subtype: 'success', request_id: 'uso', response: {
    subscription_type: 'max', rate_limits_available: true,
    rate_limits: { five_hour: { utilization: 97, resets_at: en(2) }, seven_day: { utilization: 23, resets_at: en(70) } } } } }));
});
'@)
$env:PATH = "$falso;$env:PATH"
$informe += & {
    $p = Start-Process $Exe -PassThru
    Esperar 5
    Medir $p 'registros, cerrado'
    Ir ($px + 77) ($py + 19); Boton 2; Boton 4; Esperar 1
    Capturar 'registros-1-panel'
    $c = Pixel ($px + 26) ($py + 5)
    if ($c.R -ne 244 -or $c.G -ne 119 -or $c.B -ne 107) { $script:fallos += "límites de Claude: el anillo es $c" }
    Medir $p 'registros, abierto'
    Ir ($px - 50) ($py + 122); Boton 2; Boton 4; Esperar 1
    Capturar 'registros-2-detalle'
    Medir $p 'registros, detalle'
    if ($p.HasExited) { throw 'la app se cerró leyendo registros' }
    Stop-Process -Id $p.Id -Force
}
$fondo.Close()
$informe | Tee-Object (Join-Path $Salida 'medidas.txt')
"fallos: $($script:fallos.Count) ($($script:intentos) arrastres)"
if ($script:fallos) { $script:fallos; exit 1 }
