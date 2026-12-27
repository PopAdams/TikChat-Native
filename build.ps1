param([switch]$Test, [switch]$Package)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    # Prefer the private toolchain in this workspace when available.
    $toolchain = "$PSScriptRoot\.tools\rustup\toolchains\stable-x86_64-pc-windows-gnu\bin"
    if (Test-Path -LiteralPath "$toolchain\cargo.exe") {
        $env:CARGO_HOME = "$PSScriptRoot\.tools\cargo"
        $env:RUSTUP_HOME = "$PSScriptRoot\.tools\rustup"
        $env:Path = "$toolchain;$PSScriptRoot\.tools\w64devkit\bin;$env:Path"
    }
    if ($Test) {
        cargo test --locked --release
        if ($LASTEXITCODE -ne 0) { throw 'Pengujian gagal.' }
    }
    cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw 'Build gagal.' }
    $metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $version = $metadata.packages[0].version
    $name = "TikChat Native $version.exe"
    Copy-Item -LiteralPath (Join-Path $metadata.target_directory 'release\tikchat-native.exe') -Destination $name
    $exe = Get-Item -LiteralPath $name
    if ($exe.VersionInfo.ProductVersion -ne $version -or $exe.VersionInfo.FileVersion -ne $version) {
        throw 'Versi Windows di assets/app.rc berbeda dari Cargo.toml.'
    }
    if ($version -notmatch '-' -and $exe.VersionInfo.IsPreRelease) {
        throw 'Penanda prarilis masih aktif di assets/app.rc.'
    }
    $exe | Select-Object FullName, Length
    if ($Package) {
        $out = Join-Path $PSScriptRoot 'dist'
        New-Item -ItemType Directory -Path $out -Force | Out-Null
        $archive = "TikChat-Native-v$version-windows-x64.zip"
        $zip = Join-Path $out $archive
        # Collect notices from normal dependencies in the locked Windows build.
        $hostTriple = (rustc -vV | Where-Object { $_ -like 'host: *' }) -replace '^host: ', ''
        $packages = (cargo metadata --locked --format-version 1 --filter-platform $hostTriple | ConvertFrom-Json).packages
        if ($LASTEXITCODE -ne 0) { throw 'Metadata dependensi tidak tersedia.' }
        $deps = cargo tree --locked --prefix none --edges normal --format '{p}' |
            ForEach-Object { ($_ -split ' \(', 2)[0] } | Sort-Object -Unique
        if ($LASTEXITCODE -ne 0) { throw 'Daftar dependensi gagal dibuat.' }
        $notices = Join-Path $metadata.target_directory 'THIRD-PARTY-NOTICES.txt'
        $writer = [IO.StreamWriter]::new($notices, $false, [Text.UTF8Encoding]::new($false))
        try {
            foreach ($pkg in ($packages | Sort-Object name,version)) {
                $id = "$($pkg.name) v$($pkg.version)"
                if (!$pkg.source -or $id -notin $deps) { continue }
                $files = Get-ChildItem -LiteralPath (Split-Path $pkg.manifest_path) -File |
                    Where-Object { $_.Name -match '^(LICENSE|NOTICE|COPYRIGHT|UNLICENSE|COPYING)($|[._-])' } |
                    Sort-Object Name
                if (!$files) { throw "Periksa lisensi $id sebelum mengemas rilis." }
                $writer.WriteLine("==== $id ====")
                $writer.WriteLine("https://crates.io/crates/$($pkg.name)/$($pkg.version)")
                foreach ($file in $files) {
                    $writer.WriteLine($file.Name)
                    $writer.WriteLine([IO.File]::ReadAllText($file.FullName))
                }
            }
        } finally {
            $writer.Dispose()
        }
        Compress-Archive -LiteralPath @($exe.FullName, 'MULAI.txt', 'LICENSE', 'CHANGELOG.md', $notices) -DestinationPath $zip -CompressionLevel Optimal -Force
        $hash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
        Set-Content -LiteralPath "$zip.sha256" -Value "$hash  $archive" -Encoding ASCII
        Get-Item -LiteralPath $zip, "$zip.sha256" | Select-Object FullName,Length
    }
} finally {
    Pop-Location
}
