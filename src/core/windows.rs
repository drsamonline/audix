use crate::core::{clamp_volume, AudioSession};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Mutex, OnceLock};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const WASAPI_BRIDGE_PS: &str = r#"
Add-Type -TypeDefinition @"
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;

public class WasapiBridge {
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class MMDeviceEnumerator {}
    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDeviceEnumerator {
        int NotImpl1();
        int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice ppDevice);
    }
    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMMDevice {
        int Activate(ref Guid iid, int dwClsCtx, IntPtr pActivationParams, [MarshalAs(UnmanagedType.IUnknown)] out object ppInterface);
    }
    [ComImport, Guid("77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioSessionManager2 {
        int NotImpl1(); int NotImpl2();
        int GetSessionEnumerator(out IAudioSessionEnumerator SessionEnum);
    }
    [ComImport, Guid("E2F5BB11-0570-40CA-ACDD-3AA01277DEE8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioSessionEnumerator {
        int GetCount(out int SessionCount);
        int GetSession(int SessionCount, out IAudioSessionControl Session);
    }
    [ComImport, Guid("F4B1A599-7266-4319-A8CA-E70ACB11E8CD"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioSessionControl {}
    [ComImport, Guid("bfb7ff88-7239-4fc9-8fa2-07c950be9c6d"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IAudioSessionControl2 {
        int NotImpl1(); int GetDisplayName([MarshalAs(UnmanagedType.LPWStr)] out string pRetVal);
        int NotImpl2(); int NotImpl3(); int NotImpl4(); int NotImpl5(); int NotImpl6(); int NotImpl7();
        int NotImpl8(); int NotImpl9(); int NotImpl10(); int NotImpl11();
        int GetProcessId(out uint pRetVal);
    }
    [ComImport, Guid("87CE5498-68D6-44E5-9215-6DA47EF883D8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ISimpleAudioVolume {
        int SetMasterVolume(float fLevel, ref Guid EventContext);
        int GetMasterVolume(out float pfLevel);
        int SetMute(bool bMute, ref Guid EventContext);
        int GetMute(out bool pbMute);
    }

    static IAudioSessionEnumerator GetEnum() {
        var en = (IMMDeviceEnumerator)(new MMDeviceEnumerator());
        IMMDevice dev;
        en.GetDefaultAudioEndpoint(0, 1, out dev);
        var iid = new Guid("77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F");
        object mgrObj;
        dev.Activate(ref iid, 23, IntPtr.Zero, out mgrObj);
        var mgr = (IAudioSessionManager2)mgrObj;
        IAudioSessionEnumerator sEnum;
        mgr.GetSessionEnumerator(out sEnum);
        return sEnum;
    }

    public static void List() {
        var sEnum = GetEnum();
        int count; sEnum.GetCount(out count);
        for (int i = 0; i < count; i++) {
            IAudioSessionControl ctrl; sEnum.GetSession(i, out ctrl);
            var c2 = (IAudioSessionControl2)ctrl;
            uint pid; c2.GetProcessId(out pid);
            var vol = (ISimpleAudioVolume)ctrl;
            float lvl; vol.GetMasterVolume(out lvl);
            bool muted; vol.GetMute(out muted);
            string name = "System";
            if (pid > 0) {
                try { name = Process.GetProcessById((int)pid).ProcessName; } catch { name = "pid:" + pid; }
            }
            Console.WriteLine(pid + "\t" + name + "\t" + Math.Round(lvl * 100) + "\t" + (muted ? "1" : "0"));
        }
        Console.WriteLine("END");
    }

    public static void SetVol(uint targetPid, float level) {
        var sEnum = GetEnum();
        int count; sEnum.GetCount(out count);
        Guid g = Guid.Empty;
        for (int i = 0; i < count; i++) {
            IAudioSessionControl ctrl; sEnum.GetSession(i, out ctrl);
            var c2 = (IAudioSessionControl2)ctrl;
            uint pid; c2.GetProcessId(out pid);
            if (pid == targetPid) { ((ISimpleAudioVolume)ctrl).SetMasterVolume(level, ref g); }
        }
        Console.WriteLine("OK");
    }

    public static void SetMute(uint targetPid, bool mute) {
        var sEnum = GetEnum();
        int count; sEnum.GetCount(out count);
        Guid g = Guid.Empty;
        for (int i = 0; i < count; i++) {
            IAudioSessionControl ctrl; sEnum.GetSession(i, out ctrl);
            var c2 = (IAudioSessionControl2)ctrl;
            uint pid; c2.GetProcessId(out pid);
            if (pid == targetPid) { ((ISimpleAudioVolume)ctrl).SetMute(mute, ref g); }
        }
        Console.WriteLine("OK");
    }
}
"@
while (($line = [Console]::In.ReadLine()) -ne $null) {
    $parts = $line.Split(' ')
    try {
        if ($parts[0] -eq 'LIST') { [WasapiBridge]::List() }
        elseif ($parts[0] -eq 'SET') { [WasapiBridge]::SetVol([uint32]$parts[1], [float]($parts[2]) / 100.0) }
        elseif ($parts[0] -eq 'MUTE') { [WasapiBridge]::SetMute([uint32]$parts[1], $parts[2] -eq '1') }
    } catch {
        Write-Output "ERR:$_"
        if ($parts[0] -eq 'LIST') { Write-Output "END" }
    }
}
"#;

struct PersistentBridge {
    _child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

static BRIDGE: OnceLock<Mutex<Option<PersistentBridge>>> = OnceLock::new();

fn with_bridge<F, T>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut PersistentBridge) -> Result<T, String>,
{
    let mtx = BRIDGE.get_or_init(|| Mutex::new(None));
    let mut guard = mtx.lock().map_err(|_| "Bridge mutex poisoned".to_string())?;
    if guard.is_none() {
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-InputFormat", "Text", "-Command", WASAPI_BRIDGE_PS])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn WASAPI bridge: {e}"))?;
        let stdin = child.stdin.take().ok_or("No stdin")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("No stdout")?);
        *guard = Some(PersistentBridge {
            _child: child,
            stdin,
            stdout,
        });
    }
    let bridge = guard.as_mut().ok_or("Bridge unavailable")?;
    f(bridge)
}

pub fn list_sessions_win() -> Result<Vec<AudioSession>, String> {
    with_bridge(|b| {
        writeln!(b.stdin, "LIST").map_err(|e| format!("Write failed: {e}"))?;
        let mut out = Vec::new();
        let mut line = String::new();
        loop {
            line.clear();
            let n = b.stdout.read_line(&mut line).map_err(|e| format!("Read failed: {e}"))?;
            if n == 0 || line.trim() == "END" {
                break;
            }
            let cols: Vec<&str> = line.trim().split('\t').collect();
            if cols.len() == 4 {
                let pid = cols[0].parse::<u32>().unwrap_or(0);
                let vol = clamp_volume(cols[2].parse::<i32>().unwrap_or(100));
                let muted = cols[3] == "1";
                out.push(AudioSession {
                    id: cols[0].to_string(),
                    app_name: cols[1].to_string(),
                    pid,
                    volume_pct: vol,
                    muted,
                });
            }
        }
        Ok(out)
    })
}

pub fn set_volume_win(id: &str, pct: u8) -> Result<(), String> {
    with_bridge(|b| {
        writeln!(b.stdin, "SET {id} {pct}").map_err(|e| format!("Write failed: {e}"))?;
        let mut line = String::new();
        let _ = b.stdout.read_line(&mut line);
        Ok(())
    })
}

pub fn set_mute_win(id: &str, muted: bool) -> Result<(), String> {
    let flag = if muted { "1" } else { "0" };
    with_bridge(|b| {
        writeln!(b.stdin, "MUTE {id} {flag}").map_err(|e| format!("Write failed: {e}"))?;
        let mut line = String::new();
        let _ = b.stdout.read_line(&mut line);
        Ok(())
    })
}
