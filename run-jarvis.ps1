$ErrorActionPreference = "Stop"

# Auto-locate Cargo, MSVC linker, and Windows SDK (supports VS 18 / 2022+)
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$vsRoots = @(
    "C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Tools\MSVC",
    "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC",
    "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC"
)

$msvcDir = $null
foreach ($root in $vsRoots) {
    if (Test-Path $root) {
        $msvcDir = Get-ChildItem $root -Directory | Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty FullName
        if ($msvcDir) { break }
    }
}

$sdkRoot = "C:\Program Files (x86)\Windows Kits\10"
$sdkVer = Get-ChildItem (Join-Path $sdkRoot "Lib") -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1 -ExpandProperty Name

if ($msvcDir -and $sdkVer) {
    $env:PATH = "$msvcDir\bin\Hostx64\x64;$sdkRoot\bin\$sdkVer\x64;$cargoBin;$env:PATH"
    $env:LIB = "$msvcDir\lib\x64;$sdkRoot\Lib\$sdkVer\ucrt\x64;$sdkRoot\Lib\$sdkVer\um\x64"
    $env:INCLUDE = "$msvcDir\include;$sdkRoot\Include\$sdkVer\ucrt;$sdkRoot\Include\$sdkVer\um;$sdkRoot\Include\$sdkVer\shared"
    $env:CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER = "$msvcDir\bin\Hostx64\x64\link.exe"
    $env:CC = "$msvcDir\bin\Hostx64\x64\cl.exe"
} else {
    $env:PATH = "$cargoBin;$env:PATH"
}

npm.cmd run tauri dev
