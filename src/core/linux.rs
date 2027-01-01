use crate::core::{clamp_volume, AudioSession};
use std::process::Command;

pub fn parse_pactl_sink_inputs(output: &str) -> Vec<AudioSession> {
    let mut sessions = Vec::new();
    let mut cur_id: Option<String> = None;
    let mut cur_app = String::from("unknown");
    let mut cur_pid = 0u32;
    let mut cur_vol = 100u8;
    let mut cur_muted = false;

    for line in output.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Sink Input #") {
            if let Some(id) = cur_id.take() {
                sessions.push(AudioSession {
                    id,
                    app_name: cur_app.clone(),
                    pid: cur_pid,
                    volume_pct: cur_vol,
                    muted: cur_muted,
                });
            }
            cur_id = Some(rest.trim().to_string());
            cur_app = String::from("unknown");
            cur_pid = 0;
            cur_vol = 100;
            cur_muted = false;
        } else if let Some(rest) = trimmed.strip_prefix("Mute:") {
            cur_muted = rest.trim().eq_ignore_ascii_case("yes");
        } else if trimmed.starts_with("Volume:") {
            if let Some(pct_idx) = trimmed.find('%') {
                let before = &trimmed[..pct_idx];
                if let Some(num_s) = before.split_whitespace().last() {
                    if let Ok(v) = num_s.parse::<i32>() {
                        cur_vol = clamp_volume(v);
                    }
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("application.name = ") {
            cur_app = rest.trim().trim_matches('"').to_string();
        } else if let Some(rest) = trimmed.strip_prefix("application.process.id = ") {
            cur_pid = rest.trim().trim_matches('"').parse::<u32>().unwrap_or(0);
        }
    }
    if let Some(id) = cur_id {
        sessions.push(AudioSession {
            id,
            app_name: cur_app,
            pid: cur_pid,
            volume_pct: cur_vol,
            muted: cur_muted,
        });
    }
    sessions
}

#[cfg_attr(windows, allow(dead_code))]
pub fn list_sessions_lin() -> Result<Vec<AudioSession>, String> {
    let out = Command::new("pactl")
        .args(["list", "sink-inputs"])
        .output()
        .map_err(|e| format!("pactl failed: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(parse_pactl_sink_inputs(&String::from_utf8_lossy(&out.stdout)))
}

#[cfg_attr(windows, allow(dead_code))]
pub fn set_volume_lin(id: &str, pct: u8) -> Result<(), String> {
    let out = Command::new("pactl")
        .args(["set-sink-input-volume", id, &format!("{pct}%")])
        .output()
        .map_err(|e| format!("pactl volume failed: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg_attr(windows, allow(dead_code))]
pub fn set_mute_lin(id: &str, muted: bool) -> Result<(), String> {
    let flag = if muted { "1" } else { "0" };
    let out = Command::new("pactl")
        .args(["set-sink-input-mute", id, flag])
        .output()
        .map_err(|e| format!("pactl mute failed: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pactl_sink_inputs() {
        let sample = r#"
Sink Input #42
    Mute: no
    Volume: front-left: 49152 /  75% / -7.50 dB,   front-right: 49152 /  75% / -7.50 dB
    Properties:
        application.name = "Firefox"
        application.process.id = "9812"
"#;
        let list = parse_pactl_sink_inputs(sample);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "42");
        assert_eq!(list[0].app_name, "Firefox");
        assert_eq!(list[0].pid, 9812);
        assert_eq!(list[0].volume_pct, 75);
        assert!(!list[0].muted);
    }
}
