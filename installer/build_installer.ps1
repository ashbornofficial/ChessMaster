$ErrorActionPreference = 'Stop'

$root = 'C:\Users\Itz_Amit\.gemini\antigravity\scratch\ChessPilot'
$rel = Join-Path $root 'app\build\windows\x64\runner\Release'
$icon = Join-Path $root 'app\windows\runner\resources\app_icon.ico'
$srcCs = Join-Path $root 'installer\ChessMasterSetup.cs'
$distDir = Join-Path $root 'dist'
$stageDir = Join-Path $root 'installer\_stage'
$stubExe = Join-Path $root 'installer\_stub.exe'
$zipPath = Join-Path $root 'installer\_payload.zip'
$outExe = Join-Path $distDir 'ChessMaster-Setup.exe'
$csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'

Write-Host "1) Compiling custom ChessMaster Setup stub..."
New-Item -ItemType Directory -Force -Path $distDir | Out-Null
& $csc /nologo /target:winexe /platform:x64 /optimize+ `
    /out:$stubExe `
    /win32icon:$icon `
    /r:System.dll `
    /r:System.Core.dll `
    /r:System.Drawing.dll `
    /r:System.Windows.Forms.dll `
    /r:System.IO.Compression.dll `
    /r:System.IO.Compression.FileSystem.dll `
    /r:Microsoft.CSharp.dll `
    $srcCs
if ($LASTEXITCODE -ne 0) { throw "csc compilation failed ($LASTEXITCODE)" }
Write-Host "   Stub compiled: $((Get-Item $stubExe).Length) bytes"

Write-Host "2) Staging clean production payload..."
if (Test-Path $stageDir) { Remove-Item $stageDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

$rootFiles = @(
    'chessmaster.exe',
    'chessmaster_runtime.dll',
    'flutter_windows.dll',
    'onnxruntime.dll',
    'onnxruntime_providers_shared.dll',
    'chess_detection.onnx',
    'stockfish.exe',
    'stockfish-source-3c8bf1f9ea66.txt',
    'engine_config.txt',
    'ChessMaster-LICENSE.txt'
)
foreach ($f in $rootFiles) {
    $src = Join-Path $rel $f
    if (-not (Test-Path $src)) { throw "Missing required file: $src" }
    Copy-Item $src (Join-Path $stageDir $f)
}
Copy-Item $icon (Join-Path $stageDir 'app_icon.ico')
Copy-Item (Join-Path $rel 'data') (Join-Path $stageDir 'data') -Recurse
Copy-Item (Join-Path $rel 'licenses') (Join-Path $stageDir 'licenses') -Recurse

Write-Host "3) Compressing payload ZIP..."
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stageDir, $zipPath, [System.IO.Compression.CompressionLevel]::Optimal, $false)
$zipSize = (Get-Item $zipPath).Length
$stubSize = (Get-Item $stubExe).Length
Write-Host ("   Payload ZIP: {0:N1} MB" -f ($zipSize / 1MB))

Write-Host "4) Packing single-file ChessMaster-Setup.exe..."
$fsOut = [System.IO.File]::Create($outExe)
try {
    $buf = New-Object byte[] (256 * 1024)
    foreach ($part in @($stubExe, $zipPath)) {
        $fsIn = [System.IO.File]::OpenRead($part)
        try {
            while (($n = $fsIn.Read($buf, 0, $buf.Length)) -gt 0) {
                $fsOut.Write($buf, 0, $n)
            }
        } finally { $fsIn.Dispose() }
    }
    $bw = New-Object System.IO.BinaryWriter($fsOut)
    $magic = [System.Text.Encoding]::ASCII.GetBytes('CMINST01')
    $bw.Write($magic)
    $bw.Write([Int64]$stubSize)
    $bw.Write([Int64]$zipSize)
    $bw.Flush()
} finally { $fsOut.Dispose() }

# Clean temporary build staging files
Remove-Item $stageDir -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item $stubExe, $zipPath -Force -ErrorAction SilentlyContinue

$finalInfo = Get-Item $outExe
Write-Host ("=== READY: {0} ({1:N1} MB) ===" -f $finalInfo.FullName, ($finalInfo.Length / 1MB))
