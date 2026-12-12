# Generat de PECETE pentru __APP__ (__REPO__).
# Descarcă ultima versiune din GitHub, verifică semnătura Ed25519 + SHA-256 și instalează în contul tău.
# Invoke-WebRequest nu adaugă „Mark of the Web”, deci SmartScreen nu mai evaluează fișierele descărcate astfel.
$ErrorActionPreference = 'Stop'
$Repo = '__REPO__'
$App  = '__APP__'
$Api  = if ($env:PECETE_API) { $env:PECETE_API } else { 'https://api.github.com' }
$Pub  = @'
__PUBKEY__
'@

function Fail($m) { Write-Host "EROARE: $m" -ForegroundColor Red; exit 1 }

if (-not [Environment]::Is64BitOperatingSystem) { Fail 'Sistem pe 32 de biți neacceptat.' }
$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'aarch64|arm64' } else { 'x86_64|amd64|x64' }
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$rel = Invoke-RestMethod -Uri "$Api/repos/$Repo/releases/latest" -Headers @{ 'User-Agent' = 'pecete-install' }
$cands = $rel.assets | Where-Object { $_.name -match 'windows|win64|win32|win' -and $_.name -notmatch '\.(sig|json|pub)$|SHA256SUMS|PECETE-TAG|source\.tar\.gz' }
$asset = $cands | Where-Object { $_.name -match $arch } | Select-Object -First 1
if (-not $asset) { $asset = $cands | Select-Object -First 1 }
if (-not $asset) { Fail 'Nu am găsit un fișier pentru Windows în ultima versiune.' }

$tmp = Join-Path ([IO.Path]::GetTempPath()) ("pecete-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
  $base = $asset.browser_download_url.Substring(0, $asset.browser_download_url.LastIndexOf('/'))
  $file = Join-Path $tmp $asset.name
  Write-Host "Descarc $($asset.name) ..."
  Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $file -UseBasicParsing
  try {
    Invoke-WebRequest -Uri "$base/SHA256SUMS" -OutFile (Join-Path $tmp 'SHA256SUMS') -UseBasicParsing
    Invoke-WebRequest -Uri "$base/SHA256SUMS.sig" -OutFile (Join-Path $tmp 'SHA256SUMS.sig') -UseBasicParsing
  } catch { Fail 'Lipsesc SHA256SUMS sau SHA256SUMS.sig (aplicația nu e semnată cu PECETE).' }

  $verified = $false
  $pubFile = Join-Path $tmp 'pub.pem'
  [IO.File]::WriteAllText($pubFile, $Pub.Trim() + "`n")
  if (Get-Command node -ErrorAction SilentlyContinue) {
    $js = 'const c=require("crypto"),f=require("fs");const k=c.createPublicKey(f.readFileSync(process.argv[1]));process.exit(c.verify(null,f.readFileSync(process.argv[2]),k,Buffer.from(f.readFileSync(process.argv[3],"utf8").trim(),"base64"))?0:1)'
    & node -e $js $pubFile (Join-Path $tmp 'SHA256SUMS') (Join-Path $tmp 'SHA256SUMS.sig')
    if ($LASTEXITCODE -ne 0) { Fail 'SEMNĂTURĂ INVALIDĂ. Nu instalez.' }
    $verified = $true
  } elseif ((Get-Command openssl -ErrorAction SilentlyContinue) -and ((& openssl pkeyutl -help 2>&1 | Out-String) -match 'rawin')) {
    $sig = [Convert]::FromBase64String(((Get-Content (Join-Path $tmp 'SHA256SUMS.sig') -Raw).Trim()))
    [IO.File]::WriteAllBytes((Join-Path $tmp 'sig.bin'), $sig)
    & openssl pkeyutl -verify -pubin -inkey $pubFile -rawin -in (Join-Path $tmp 'SHA256SUMS') -sigfile (Join-Path $tmp 'sig.bin') 2>$null | Out-Null
    if ($LASTEXITCODE -ne 0) { Fail 'SEMNĂTURĂ INVALIDĂ. Nu instalez.' }
    $verified = $true
  } elseif ($env:PECETE_ALLOW_UNVERIFIED -eq '1') {
    Write-Host 'Atenție: nu pot verifica semnătura. Continui doar cu suma SHA-256, la cererea ta.' -ForegroundColor Yellow
  } else {
    Fail 'Nu pot verifica semnătura: instalează Node.js sau OpenSSL 3 (sau setează PECETE_ALLOW_UNVERIFIED=1 pe răspunderea ta).'
  }
  if ($verified) { # semnătura trebuie să fie a acestei versiuni, nu a uneia vechi reîncărcate
    $sha = [Security.Cryptography.SHA256]::Create()
    $th = ([BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes("pecete-tag:" + $rel.tag_name))) -replace '-', '').ToLower()
    $tl = Get-Content (Join-Path $tmp 'SHA256SUMS') | Where-Object { $_ -eq ($th + '  PECETE-TAG') }
    if (-not $tl) { Fail "Semnătura nu este legată de versiunea $($rel.tag_name) (posibilă versiune veche reîncărcată). Nu instalez." }
  }

  $line = Get-Content (Join-Path $tmp 'SHA256SUMS') | Where-Object { $_ -match ("  " + [regex]::Escape($asset.name) + '$') } | Select-Object -First 1
  if (-not $line) { Fail "$($asset.name) nu apare în SHA256SUMS." }
  $want = $line.Substring(0, 64).ToLower()
  $got = (Get-FileHash -Algorithm SHA256 -Path $file).Hash.ToLower()
  if ($got -ne $want) { Fail 'Suma SHA-256 nu corespunde. Nu instalez.' }
  if ($verified) { Write-Host 'Semnătură PECETE validă, SHA-256 corect.' -ForegroundColor Green }
  else { Write-Host 'SHA-256 corect (semnătura neverificată).' -ForegroundColor Yellow }

  $dest = Join-Path $env:LOCALAPPDATA "Programs\$App"
  switch -Regex ($asset.name) {
    '\.zip$' {
      if (Test-Path $dest) { Remove-Item $dest -Recurse -Force }
      Expand-Archive -Path $file -DestinationPath $dest -Force
      Write-Host "Instalat în $dest"
    }
    '\.msi$' { Start-Process msiexec.exe -ArgumentList '/i', "`"$file`"" -Wait }
    '\.exe$' { Start-Process -FilePath $file -Wait }
    default {
      New-Item -ItemType Directory -Force -Path $dest | Out-Null
      Copy-Item $file $dest -Force
      Write-Host "Copiat în $dest"
    }
  }
} finally { Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue }
