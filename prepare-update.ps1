param(
    [Parameter(Mandatory)][string]$BaseUrl,
    [Parameter(Mandatory)][ValidateNotNullOrEmpty()][string]$Notes
)

$ErrorActionPreference = 'Stop'
$distribution = [uri]$BaseUrl
if (!$distribution.IsAbsoluteUri -or $distribution.Scheme -ne 'https' -or
    $distribution.UserInfo -or $distribution.Query -or $distribution.Fragment) {
    throw 'BaseUrl must be an HTTPS base URL without credentials, a query, or a fragment.'
}
if ([string]::IsNullOrWhiteSpace($Notes)) { throw 'English release notes are required.' }

$config = Get-Content -Raw -LiteralPath "$PSScriptRoot/src-tauri/tauri.conf.json" | ConvertFrom-Json
$bundle = Join-Path $PSScriptRoot 'src-tauri/target/release/bundle/nsis'
$installers = @(Get-ChildItem -LiteralPath $bundle -Filter "Werger_$($config.version)_x64-setup.exe" -File)
if ($installers.Count -ne 1) { throw 'Expected one x64 NSIS installer for the current version.' }
$installer = $installers[0]
$signature = (Get-Content -LiteralPath "$($installer.FullName).sig" -Raw).Trim()
if (!$signature) { throw 'Installer signature is missing.' }

$output = Join-Path $PSScriptRoot 'update-dist'
New-Item -ItemType Directory -Force -Path $output | Out-Null
Copy-Item -LiteralPath $installer.FullName -Destination $output -Force
$downloadUrl = "$($distribution.AbsoluteUri.TrimEnd('/'))/$([uri]::EscapeDataString($installer.Name))"
$manifest = @{
    version = $config.version
    notes = $Notes
    pub_date = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    platforms = @{
        'windows-x86_64' = @{
            url = $downloadUrl
            signature = $signature
        }
    }
}
$manifest | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $output 'latest.json') -Encoding utf8NoBOM
