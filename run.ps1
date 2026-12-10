# Vuuut control script for Windows.
#   .\run start|stop|restart|status|build|upgrade|rebuild|test|log|seed-languages
#
# The counterpart of run.sh, command for command. Windows has none of what that
# script is written against -- lsof, ps, kill, python3 -- so each of those jobs
# is done with what the system itself provides.
#
# Start it through run.cmd (`.\run start`), which gets past the default
# execution policy: a Restricted machine refuses to run a .ps1 directly.
#
# Kept to plain ASCII on purpose. Windows PowerShell reads a script with no
# byte-order mark in the machine's own code page, so anything else in the
# messages below would come out garbled on some machines.
param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$CommandArgs
)

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
Set-Location -LiteralPath $root

# Private per-machine settings, never committed (see .env.example). Plain
# KEY=value lines, '#' comments, optional quotes. A variable already set in the
# shell wins over the file, so a one-off `$env:GHOST_SERVER__PORT=2000; .\run start`
# still works.
function Import-EnvFile([string]$Path) {
    foreach ($line in [IO.File]::ReadAllLines($Path)) {
        $text = $line.Trim()
        if ($text -eq '' -or $text.StartsWith('#')) { continue }
        $text = $text -replace '^export\s+', ''
        $name, $value = $text -split '=', 2
        if ($name -notmatch '^[A-Za-z0-9_]+$') {
            Write-Warning "ignoring malformed line in ${Path}: $text"
            continue
        }
        if ([Environment]::GetEnvironmentVariable($name) -ne $null) { continue }
        $value = [string]$value
        $quoted = $value.Length -ge 2 -and (($value.StartsWith('"') -and $value.EndsWith('"')) -or ($value.StartsWith("'") -and $value.EndsWith("'")))
        if ($quoted) { $value = $value.Substring(1, $value.Length - 2) }
        [Environment]::SetEnvironmentVariable($name, $value)
    }
}
if (Test-Path -LiteralPath '.env') { Import-EnvFile (Join-Path $root '.env') }

# Local runs serve the admin and page-builder CSS/JS straight from the source
# tree, so editing them needs a browser refresh, not a rebuild. Production
# never goes through this script. Set VUUUT_DEV_ASSETS=0 to test the embedded copies.
if (-not $env:VUUUT_DEV_ASSETS) { $env:VUUUT_DEV_ASSETS = '1' }

$bin = Join-Path $root 'target\release\vuuut.exe'

# The port, the site's URL and the content directory are read from GHOST_*
# by the server itself (GHOST_SERVER__PORT sets server.port, and so on), so
# this is the one place a checkout learns about the machine it landed on.
$port = $env:GHOST_SERVER__PORT
if (-not $port) { $port = '1971' }
if ($port -notmatch '^\d+$') {
    Write-Output "GHOST_SERVER__PORT must be a port number, not '$port'"
    exit 1
}
$url = "http://localhost:$port"

# One pidfile per port, so two instances on one machine cannot stop each
# other. The default port keeps the unsuffixed names.
$suffix = ''
if ($port -ne '1971') { $suffix = "-$port" }
$temp = [IO.Path]::GetTempPath()
$pidFile = Join-Path $temp "ghost-rust$suffix.pid"
$log = Join-Path $temp "ghost-rust$suffix.log"

$code = 0

# Cargo's own exit code is the right one to leave with.
function Invoke-Cargo([string[]]$CargoArgs) {
    & cargo @CargoArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

function Get-SavedId {
    if (Test-Path -LiteralPath $pidFile) {
        $saved = Get-Content -LiteralPath $pidFile | Select-Object -First 1
        $saved = ("$saved").Trim() -as [int]
        if ($saved) { return $saved }
    }
}

# Recognise both release executables so the first upgrade can stop the
# previous server before starting Vuuut.
function Test-IsVuuut([int]$Id) {
    $process = Get-Process -Id $Id -ErrorAction SilentlyContinue
    return [bool]($process -and $process.ProcessName -match '^(vuuut|ghost)$')
}

# Whatever is listening on the port, started by this script or not.
function Get-Listener {
    $connection = Get-NetTCPConnection -State Listen -LocalPort ([int]$port) -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($connection) { return [int]$connection.OwningProcess }
}

# The same, but only if it is this project's server. A start that fails
# because something else owns the port is a different problem from a stale
# instance of our own, and only one of the two is ours to kill.
function Get-VuuutListener {
    $listener = Get-Listener
    if ($listener -and (Test-IsVuuut $listener)) { return $listener }
}

# What is holding the port, for an error message.
function Get-ListenerDescription([int]$Id) {
    $process = Get-Process -Id $Id -ErrorAction SilentlyContinue
    if (-not $process) { return "$Id (no longer running)" }
    $where = ''
    if ($process.Path) { $where = ' (' + $process.Path + ')' }
    return "$Id $($process.ProcessName)$where"
}

# The last few lines of the log, without the colour codes the logger writes
# to a file. For a message on screen, where they would only be noise.
function Get-LogTail([int]$Count) {
    Get-Content -LiteralPath $log -Tail $Count | ForEach-Object { '  ' + ($_ -replace '\x1b\[[0-9;]*m', '') }
}

function Start-Detached([string]$Exe, [string]$Directory, [string]$LogPath) {
    if (-not ('Vuuut.ServerLauncher' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

namespace Vuuut
{
    public static class ServerLauncher
    {
        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        struct StartupInfo
        {
            public int cb;
            public string lpReserved, lpDesktop, lpTitle;
            public int dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags;
            public short wShowWindow, cbReserved2;
            public IntPtr lpReserved2, hStdInput, hStdOutput, hStdError;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct StartupInfoEx
        {
            public StartupInfo StartupInfo;
            public IntPtr lpAttributeList;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct ProcessInformation
        {
            public IntPtr hProcess, hThread;
            public int dwProcessId, dwThreadId;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct SecurityAttributes
        {
            public int nLength;
            public IntPtr lpSecurityDescriptor;
            public int bInheritHandle;
        }

        [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
        static extern SafeFileHandle CreateFile(string name, int access, int share, ref SecurityAttributes attributes, int disposition, int flags, IntPtr templateFile);
        [DllImport("kernel32.dll", SetLastError = true)]
        static extern int SetFilePointer(SafeFileHandle handle, int distance, IntPtr high, int method);
        // Named apart from its entry point on purpose. Under Windows PowerShell
        // the first call of an extern that carries this name itself dies with
        // EntryPointNotFoundException; bound through EntryPoint it is found.
        [DllImport("kernel32.dll", SetLastError = true, EntryPoint = "InitializeProcThreadAttributeList")]
        static extern int InitProcThreadAttrList(IntPtr list, int count, int flags, ref IntPtr size);
        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool UpdateProcThreadAttribute(IntPtr list, int flags, IntPtr attribute, IntPtr value, IntPtr size, IntPtr previousValue, IntPtr returnSize);
        [DllImport("kernel32.dll")]
        static extern void DeleteProcThreadAttributeList(IntPtr list);
        [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
        static extern bool CreateProcess(string applicationName, StringBuilder commandLine, IntPtr processAttributes, IntPtr threadAttributes, bool inheritHandles, int creationFlags, IntPtr environment, string currentDirectory, ref StartupInfoEx startupInfo, out ProcessInformation processInformation);
        [DllImport("kernel32.dll")]
        static extern bool CloseHandle(IntPtr handle);

        const int GENERIC_READ = unchecked((int)0x80000000);
        const int GENERIC_WRITE = 0x40000000;
        const int FILE_SHARE_READ = 1;
        const int FILE_SHARE_WRITE = 2;
        const int OPEN_EXISTING = 3;
        const int OPEN_ALWAYS = 4;
        const int FILE_ATTRIBUTE_NORMAL = 0x80;
        const int FILE_END = 2;
        const int STARTF_USESTDHANDLES = 0x100;
        const int EXTENDED_STARTUPINFO_PRESENT = 0x80000;
        const int DETACHED_PROCESS = 0x8;
        const int PROC_THREAD_ATTRIBUTE_HANDLE_LIST = 0x20002;

        public static int Start(string exe, string directory, string log)
        {
            SecurityAttributes inheritable = new SecurityAttributes();
            inheritable.nLength = Marshal.SizeOf(typeof(SecurityAttributes));
            inheritable.bInheritHandle = 1;

            // Append, as run.sh does: the log is the history of every start.
            SafeFileHandle output = CreateFile(log, GENERIC_WRITE, FILE_SHARE_READ, ref inheritable, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, IntPtr.Zero);
            if (output.IsInvalid) throw new Win32Exception(Marshal.GetLastWin32Error());
            try
            {
                if (SetFilePointer(output, 0, IntPtr.Zero, FILE_END) == -1) throw new Win32Exception(Marshal.GetLastWin32Error());

                // Nothing to read from, which is what /dev/null does for run.sh.
                SafeFileHandle input = CreateFile("NUL", GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, ref inheritable, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, IntPtr.Zero);
                if (input.IsInvalid) throw new Win32Exception(Marshal.GetLastWin32Error());
                try
                {
                    StartupInfoEx startup = new StartupInfoEx();
                    startup.StartupInfo.cb = Marshal.SizeOf(typeof(StartupInfoEx));
                    startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
                    startup.StartupInfo.hStdInput = input.DangerousGetHandle();
                    startup.StartupInfo.hStdOutput = output.DangerousGetHandle();
                    startup.StartupInfo.hStdError = output.DangerousGetHandle();

                    // Only those three handles are inherited. Everything else this
                    // script is holding -- a pipe some editor is reading, say --
                    // stays behind with it, which is what close_fds=True does for
                    // run.sh.
                    IntPtr size = IntPtr.Zero;
                    InitProcThreadAttrList(IntPtr.Zero, 1, 0, ref size);
                    IntPtr list = Marshal.AllocHGlobal(size);
                    IntPtr handles = Marshal.AllocHGlobal(IntPtr.Size * 3);
                    try
                    {
                        InitProcThreadAttrList(list, 1, 0, ref size);
                        Marshal.WriteIntPtr(handles, 0, startup.StartupInfo.hStdInput);
                        Marshal.WriteIntPtr(handles, IntPtr.Size, startup.StartupInfo.hStdOutput);
                        Marshal.WriteIntPtr(handles, IntPtr.Size * 2, startup.StartupInfo.hStdError);
                        if (!UpdateProcThreadAttribute(list, 0, (IntPtr)PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles, (IntPtr)(IntPtr.Size * 3), IntPtr.Zero, IntPtr.Zero))
                            throw new Win32Exception(Marshal.GetLastWin32Error());

                        // DETACHED_PROCESS gives the server no console at all, so it
                        // outlives the terminal that ran this script and Ctrl+C in
                        // that terminal never reaches it: what start_new_session
                        // does for run.sh.
                        ProcessInformation process;
                        bool started = CreateProcess(exe, new StringBuilder("\"" + exe + "\""), IntPtr.Zero, IntPtr.Zero, true, DETACHED_PROCESS | EXTENDED_STARTUPINFO_PRESENT, IntPtr.Zero, directory, ref startup, out process);
                        if (!started) throw new Win32Exception(Marshal.GetLastWin32Error());
                        CloseHandle(process.hThread);
                        CloseHandle(process.hProcess);
                        return process.dwProcessId;
                    }
                    finally
                    {
                        DeleteProcThreadAttributeList(list);
                        Marshal.FreeHGlobal(list);
                        Marshal.FreeHGlobal(handles);
                    }
                }
                finally { input.Dispose(); }
            }
            finally { output.Dispose(); }
        }
    }
}
'@
    }
    return [Vuuut.ServerLauncher]::Start($Exe, $Directory, $LogPath)
}

function Start-Server {
    $saved = Get-SavedId
    if (Test-IsVuuut $saved) {
        Write-Output "already running (pid $saved) at $url"
        return
    }
    Remove-Item -LiteralPath $pidFile -ErrorAction SilentlyContinue

    # An instance whose pidfile was lost still serves the site, and starting a
    # second one on the same port only produces a process that exits a moment
    # later. Adopt it instead, so stop/restart can reach it from here on.
    $existing = Get-VuuutListener
    if ($existing) {
        Set-Content -LiteralPath $pidFile -Value $existing
        Write-Output "already running (pid $existing, adopted) at $url"
        return
    }
    $other = Get-Listener
    if ($other) {
        Write-Output "port $port is held by something that is not this server:"
        Write-Output ('  ' + (Get-ListenerDescription $other))
        Write-Output 'stop it, or set GHOST_SERVER__PORT to a free port.'
        $script:code = 1
        return
    }

    if (-not (Test-Path -LiteralPath $bin)) {
        Write-Output 'no binary -- building first...'
        Invoke-Cargo @('build', '--release')
    }

    try {
        $started = [int](Start-Detached $bin $root $log)
    } catch {
        Write-Output ('failed to start: ' + $_.Exception.InnerException.Message)
        $script:code = 1
        return
    }
    Set-Content -LiteralPath $pidFile -Value $started

    # Wait for it to serve rather than assuming it will. Most startup failures
    # -- a busy port, a migration that will not apply, a bad config -- happen
    # within the first second and leave nothing behind but the log.
    $exited = $false
    $listening = $false
    foreach ($i in 1..50) {
        if (-not (Get-Process -Id $started -ErrorAction SilentlyContinue)) {
            $exited = $true
            break
        }
        if ((Get-Listener) -eq $started) {
            $listening = $true
            break
        }
        Start-Sleep -Milliseconds 100
    }
    if ($exited) {
        Remove-Item -LiteralPath $pidFile -ErrorAction SilentlyContinue
        Write-Output "failed to start -- last lines of ${log}:"
        if (Test-Path -LiteralPath $log) { Get-LogTail 15 }
        $script:code = 1
    } elseif ($listening) {
        Write-Output "started (pid $started) -- $url (log: $log)"
    } else {
        # Running, but nothing on the port yet. Worth saying plainly: the
        # process being up is not the same as the site being up.
        Write-Output "started (pid $started) but nothing is listening on $port yet -- check $log"
        $script:code = 1
    }
}

function Stop-Server {
    $saved = Get-SavedId
    $target = Get-VuuutListener
    if (Test-IsVuuut $saved) {
        $target = $saved
    }
    # A stale or missing pidfile falls back to the port, so an instance this
    # script did not start can still be stopped.
    Remove-Item -LiteralPath $pidFile -ErrorAction SilentlyContinue
    if (-not $target) {
        $other = Get-Listener
        if ($other) {
            Write-Output "not running -- but port $port is held by:"
            Write-Output ('  ' + (Get-ListenerDescription $other))
        } else {
            Write-Output 'not running'
        }
        return
    }

    # Windows has no polite signal to send a console program: Stop-Process ends
    # it outright, which is where run.sh arrives after five ignored seconds.
    Stop-Process -Id $target -Force -ErrorAction SilentlyContinue
    foreach ($i in 1..50) {
        if (-not (Get-Process -Id $target -ErrorAction SilentlyContinue)) { break }
        Start-Sleep -Milliseconds 100
    }
    if (Get-Process -Id $target -ErrorAction SilentlyContinue) {
        Write-Output "could not stop pid $target"
        $script:code = 1
    } else {
        Write-Output "stopped (pid $target)"
    }
}

function Show-Status {
    $saved = Get-SavedId
    $listener = Get-Listener
    if (Test-IsVuuut $saved) {
        Write-Output "running (pid $saved) at $url"
    } elseif ($listener -and (Test-IsVuuut $listener)) {
        Write-Output "running (pid $listener) at $url -- started outside this script"
    } elseif ($listener) {
        Write-Output "not running -- port $port is held by:"
        Write-Output ('  ' + (Get-ListenerDescription $listener))
    } else {
        Write-Output 'not running'
    }
}

$command = 'start'
if ($CommandArgs.Count -gt 0) { $command = $CommandArgs[0] }
$rest = @($CommandArgs | Select-Object -Skip 1)

switch ($command) {
    'start' { Start-Server }
    'stop' { Stop-Server }
    # `stop || true; start`: an instance that will not stop must not be what
    # keeps a restart from trying.
    'restart' { Stop-Server; $script:code = 0; Start-Server }
    'status' { Show-Status }
    'seed-languages' { & $bin seed-languages; $script:code = $LASTEXITCODE }
    'build' { Invoke-Cargo @('build', '--release') }
    'upgrade' { Invoke-Cargo @('build', '--locked', '--release'); Stop-Server; $script:code = 0; Start-Server }
    'rebuild' { Invoke-Cargo @('clean'); Invoke-Cargo @('build', '--release') }
    # With .env loaded, so GHOST_REFERENCE_DIR / GSCAN_PATH / GHOST_TEST_MYSQL_URL
    # reach the tests without being typed each time.
    'test' { Invoke-Cargo (@('test', '--workspace') + $rest) }
    'log' {
        if (Test-Path -LiteralPath $log) {
            Get-Content -LiteralPath $log -Tail 15 -Wait
        } else {
            Write-Output "no log yet -- $log is written by the first start"
        }
    }
    default {
        Write-Output 'usage: run start|stop|restart|status|build|upgrade|rebuild|test|log|seed-languages   (settings: .env, see .env.example)'
    }
}
exit $code
