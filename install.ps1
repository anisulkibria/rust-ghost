# Install the Vuuut binary on Windows.
#
#   irm https://raw.githubusercontent.com/anisulkibria/vuuut/main/install.ps1 | iex
#
# Downloads the release zip from GitHub, checks its SHA-256 against the
# published one, and puts vuuut.exe in %LOCALAPPDATA%\Programs\Vuuut, which
# is added to your user PATH.
#
# Optional environment:
#   VUUUT_INSTALL_VERSION  a tag such as v7.0.0 (default: the latest release)
#   VUUUT_INSTALL_DIR      where to put vuuut.exe
#   VUUUT_INSTALL_REPO     owner/repo on GitHub (default: anisulkibria/vuuut)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repo = if ($env:VUUUT_INSTALL_REPO) { $env:VUUUT_INSTALL_REPO } else { 'anisulkibria/vuuut' }
$version = $env:VUUUT_INSTALL_VERSION
$target = 'x86_64-pc-windows-msvc'
if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') {
    Write-Host "Vuuut install: Windows release builds are x86_64; this machine is $($env:PROCESSOR_ARCHITECTURE). Build from source (see README.md)."
    return
}

if (-not $version) {
    $latest = Invoke-WebRequest -Uri "https://github.com/$repo/releases/latest" -MaximumRedirection 5 -UseBasicParsing
    $version = ($latest.BaseResponse.ResponseUri, $latest.BaseResponse.RequestMessage.RequestUri | Where-Object { $_ } | Select-Object -First 1).Segments[-1]
    if ($version -notlike 'v*') { throw "Could not find the latest release of $repo" }
}

$name = "vuuut-$version-$target"
$base = "https://github.com/$repo/releases/download/$version"
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("vuuut-" + [Guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    Write-Host "Downloading Vuuut $version for $target"
    Invoke-WebRequest -Uri "$base/$name.zip" -OutFile "$tmp\$name.zip" -UseBasicParsing
    Invoke-WebRequest -Uri "$base/$name.zip.sha256" -OutFile "$tmp\$name.zip.sha256" -UseBasicParsing
    $want = ((Get-Content "$tmp\$name.zip.sha256" -Raw).Trim() -split '\s+')[0].ToLower()
    $got = (Get-FileHash "$tmp\$name.zip" -Algorithm SHA256).Hash.ToLower()
    if ($want -ne $got) { throw "Checksum mismatch (expected $want, got $got)" }

    Expand-Archive "$tmp\$name.zip" -DestinationPath $tmp -Force
    $dir = if ($env:VUUUT_INSTALL_DIR) { $env:VUUUT_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\Vuuut' }
    New-Item -ItemType Directory $dir -Force | Out-Null
    Copy-Item "$tmp\$name\*" $dir -Recurse -Force

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (-not (($userPath -split ';') -contains $dir)) {
        [Environment]::SetEnvironmentVariable('Path', ($userPath.TrimEnd(';') + ";$dir").TrimStart(';'), 'User')
        Write-Host "Added $dir to your PATH (open a new terminal to use it)."
    }
    Write-Host "Installed Vuuut $version to $dir\vuuut.exe"
    Write-Host "Next: make a folder for your site, cd into it and run 'vuuut setup' (docs\install.md)."
}
finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
