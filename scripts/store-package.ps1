# Packs the PC app for the Microsoft Store (docs/stores/microsoft-store.md), on Windows with
# the Windows SDK:
#
#     ./scripts/store-package.ps1 -Program pc/target/release -Out dist/store
#
# -Try also installs the package on this computer, signed with a certificate made for the
# test and thrown away after, opens the app and says what Windows made of it. For GitHub's
# clean computers only: it trusts that certificate while it runs.
param(
  [Parameter(Mandatory)] [string]$Program,
  [Parameter(Mandatory)] [string]$Out,
  [switch]$Try
)
$ErrorActionPreference = "Stop"

function Find-Tool($name) {
  $found = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\$name" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
  if (-not $found) { throw "$name isn't here: install the Windows SDK" }
  $found.FullName
}
function Invoke-Tool($tool, [string[]]$with) {
  # A tool's warnings aren't errors here: only how it ends counts
  $ErrorActionPreference = "Continue"
  $said = & $tool @with 2>&1
  if ($LASTEXITCODE -ne 0) { $said | Write-Host; throw "$(Split-Path $tool -Leaf) stopped with $LASTEXITCODE" }
}

$slug = node scripts/product.mjs slug
$version = node scripts/product.mjs version
$folder = Join-Path ([IO.Path]::GetTempPath()) "store-package-$([guid]::NewGuid())"
New-Item -ItemType Directory -Force $Out | Out-Null
node scripts/store-package.mjs $Program $folder
if ($LASTEXITCODE -ne 0) { exit 1 }

# The list of icons at every size, which Windows picks from
$makepri = Find-Tool makepri.exe
$config = Join-Path ([IO.Path]::GetTempPath()) "store-priconfig.xml"
Invoke-Tool $makepri "createconfig", "/cf", $config, "/dq", "en-US", "/o"
Invoke-Tool $makepri "new", "/pr", $folder, "/cf", $config, "/of", (Join-Path $folder "resources.pri"), "/o"

$package = Join-Path (Resolve-Path $Out) "$slug-store-$version.msix"
Invoke-Tool (Find-Tool makeappx.exe) "pack", "/d", $folder, "/p", $package, "/o"
"Packed {0}: {1:N1} MB" -f (Split-Path $package -Leaf), ((Get-Item $package).Length / 1MB)
if (-not $Try) { return }

[xml]$manifest = Get-Content (Join-Path $folder "AppxManifest.xml")
$identity = $manifest.Package.Identity
$signed = Join-Path ([IO.Path]::GetTempPath()) "store-try.msix"
Copy-Item $package $signed -Force
$certificate = New-SelfSignedCertificate -Type Custom -Subject $identity.Publisher -KeyUsage DigitalSignature -CertStoreLocation Cert:\CurrentUser\My -TextExtension "2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}"
$public = Join-Path ([IO.Path]::GetTempPath()) "store-try.cer"
Export-Certificate -Cert $certificate -FilePath $public | Out-Null
$trusted = Import-Certificate -FilePath $public -CertStoreLocation Cert:\LocalMachine\TrustedPeople
try {
  Invoke-Tool (Find-Tool signtool.exe) "sign", "/fd", "SHA256", "/sha1", $certificate.Thumbprint, $signed
  Add-AppxPackage -Path $signed
  $installed = Get-AppxPackage -Name $identity.Name
  "Installed: $($installed.PackageFullName)"
  $rules = @(Get-NetFirewallRule | Where-Object { $_.DisplayName -like "*$($manifest.Package.Properties.DisplayName)*" -or $_.Owner -and $_.Name -like "*$($installed.PackageFamilyName)*" })
  "Firewall rules: $($rules.Count)"
  $rules | ForEach-Object { $port = $_ | Get-NetFirewallPortFilter; "  $($_.Direction) $($_.Action) $($_.Profile) $($port.Protocol) $($port.LocalPort)" }

  Start-Process "shell:AppsFolder\$($installed.PackageFamilyName)!App"
  Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
  $UIA = [System.Windows.Automation.AutomationElement]
  $window = $null
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while (-not $window -and $clock.Elapsed.TotalSeconds -lt 40) {
    Start-Sleep -Milliseconds 300
    $app = Get-Process deck-app -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $app) { continue }
    $mine = New-Object System.Windows.Automation.PropertyCondition($UIA::ProcessIdProperty, $app.Id)
    foreach ($w in $UIA::RootElement.FindAll([System.Windows.Automation.TreeScope]::Children, $mine)) {
      if ($w.Current.BoundingRectangle.Width -gt 300) { $window = $w }
    }
  }
  if (-not $window) { throw "The store's copy didn't open a window in 40 seconds" }
  "Opened: $($window.Current.Name), in $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s"
  Start-Sleep -Seconds 5
  $app.Refresh()
  if ($app.HasExited) { throw "The store's copy closed by itself ($($app.ExitCode))" }
  "Listening on: " + ((Get-NetTCPConnection -OwningProcess $app.Id -State Listen | ForEach-Object { "$($_.LocalAddress):$($_.LocalPort)" } | Sort-Object -Unique) -join ", ")
  $mb = [math]::Round($app.WorkingSet64 / 1MB, 1)
  "Memory: $mb MB"
  $own = Join-Path $env:LOCALAPPDATA "Packages\$($installed.PackageFamilyName)\LocalCache\Roaming"
  "Its settings are in the package's own folder: $(Test-Path (Join-Path $own (Select-String -Path product.toml -Pattern '^DATA_FOLDER = "(.+)"').Matches[0].Groups[1].Value))"
  Stop-Process -Id $app.Id -Force
  Start-Sleep -Seconds 1
  Remove-AppxPackage -Package $installed.PackageFullName
  "Removed: $(-not (Get-AppxPackage -Name $identity.Name))"
} finally {
  Remove-Item $trusted.PSPath, "Cert:\CurrentUser\My\$($certificate.Thumbprint)" -ErrorAction SilentlyContinue
}
