# SPDX-License-Identifier: Apache-2.0
# Certificat Authenticode PROPRIU (autosemnat), pentru calculatoarele pe care îl declari de încredere
# (ex.: stațiile tale / ale organizației, prin import manual sau GPO). SmartScreen pe alte PC-uri tot avertizează.
param([string]$Subject = "CN=Alexio Code Signing", [string]$Out = ".")
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject $Subject -KeyAlgorithm RSA -KeyLength 3072 `
  -HashAlgorithm SHA256 -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddYears(3)
Export-Certificate -Cert $cert -FilePath (Join-Path $Out "pecete-publisher.cer") | Out-Null
$pwd = Read-Host -AsSecureString "Parolă pentru .pfx"
Export-PfxCertificate -Cert $cert -FilePath (Join-Path $Out "pecete-publisher.pfx") -Password $pwd | Out-Null
Write-Host "Gata. Distribuie doar pecete-publisher.cer; păstrează .pfx secret."
Write-Host "Semnare:  Set-AuthenticodeSignature .\app.exe -Certificate `$cert -TimestampServer http://timestamp.digicert.com"
Write-Host "Încredere pe un PC (administrator): Import-Certificate pecete-publisher.cer -CertStoreLocation Cert:\LocalMachine\TrustedPublisher ; apoi și în Root."
