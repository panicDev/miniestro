# The competitors on a Windows runner, laid out as the benchmark expects on Windows (see
# crates/miniestro-bench/src/tools.rs): Maestro in bench/tools, and miniestro's Linux build in the WSL
# distribution. Run from the repository; $env:WSL_DISTRO names the distribution. Only the tools in $env:BENCH_TOOLS (comma-separated;
# all when unset) are set up. speedrun only when named: it cannot run on these runners (see
# run-android-windows.ps1), so the default set leaves it out.
$ErrorActionPreference = "Stop"
$tools = Join-Path $PWD "bench\tools"
New-Item -ItemType Directory -Force $tools | Out-Null
$temp = $env:RUNNER_TEMP
$bench = $env:BENCH_TOOLS -replace " ", ""
function Wanted([string]$tool) { -not $bench -or ",$bench," -like "*,$tool,*" }
function Named([string]$tool) { $bench -and ",$bench," -like "*,$tool,*" }
# Maestro 2.12.1.
if (Wanted "maestro") {
    Invoke-WebRequest https://github.com/mobile-dev-inc/maestro/releases/download/cli-2.12.1/maestro.zip -OutFile "$temp\maestro.zip"
    Expand-Archive "$temp\maestro.zip" -DestinationPath "$tools\maestro-2.12.1" -Force
}

# In WSL: miniestro's Linux build (and speedrun 0.2.11, when named) where the harness looks for
# them, and a Linux adb that talks to the Windows adb server (WSL 1 shares Windows' network).
$speedrun = Named "speedrun"
if ((Wanted "miniestro") -or $speedrun) {
    $wslPath = { param($p) (wsl -d $env:WSL_DISTRO -u root -- wslpath -a ($p -replace '\\', '/')).Trim() }
    $linux = & $wslPath $env:MINIESTRO_LINUX_DIR
    # The downloads are made here, not in WSL (which then needs neither curl nor unzip).
    # platform-tools r37.0.1: what platform-tools-latest was for every batch so far, pinned so the
    # adb client miniestro's Linux build talks through stays the same; from the workflow's cache.
    $pt = Join-Path $tools "platform-tools_r37.0.1-linux.zip"
    if (-not (Test-Path $pt)) {
        Invoke-WebRequest https://dl.google.com/android/repository/platform-tools_r37.0.1-linux.zip -OutFile $pt -MaximumRetryCount 10 -RetryIntervalSec 15
    }
    if ((Get-FileHash $pt -Algorithm SHA1).Hash -ne "477254AA5F903C15CF51001717BDF347FB6B53E0") {
        Remove-Item $pt
        throw "platform-tools_r37.0.1-linux.zip is not the one Google lists"
    }
    $ptLinux = & $wslPath $pt
    $getSpeedrun = if ($speedrun) {
        $tar = Join-Path $temp "speedrun-linux.tar.gz"
        Invoke-WebRequest https://github.com/hubastard/speedrun/releases/download/v0.2.11/speedrun-v0.2.11-linux-x86_64.tar.gz -OutFile $tar -MaximumRetryCount 10 -RetryIntervalSec 15
        $tarLinux = & $wslPath $tar
        @"
mkdir -p /opt/bench/speedrun
tar xzf '$tarLinux' -C /opt/bench/speedrun
ls -R /opt/bench/speedrun | head
"@
    } else { "" }
    # The zip unpacked by WSL's Python (the WSL timer's), which keeps no file modes: adb made
    # executable again.
    $script = @"
set -e
mkdir -p /opt/bench
$getSpeedrun
install -m 755 $linux/miniestro /opt/bench/miniestro
rm -rf /opt/platform-tools
python3 -m zipfile -e '$ptLinux' /opt
chmod 755 /opt/platform-tools/adb
ln -sf /opt/platform-tools/adb /usr/local/bin/adb
adb version
"@
    wsl -d $env:WSL_DISTRO -u root -- bash -c ($script -replace "`r", "")
    if ($LASTEXITCODE -ne 0) { throw "WSL setup failed" }
    if ($speedrun) {
        $sr = (wsl -d $env:WSL_DISTRO -u root -- bash -c "find /opt/bench/speedrun -type f -name speedrun | head -1").Trim()
        wsl -d $env:WSL_DISTRO -u root -- chmod +x $sr
        "SPEEDRUN_BIN=$sr" | Out-File -Append -Encoding utf8 $env:GITHUB_ENV
        Write-Output "speedrun in WSL: $sr"
    }
    "MINIESTRO_LINUX_BIN=/opt/bench/miniestro" | Out-File -Append -Encoding utf8 $env:GITHUB_ENV
}
