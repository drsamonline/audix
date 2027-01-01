pub mod linux;
pub mod windows;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioSession {
    pub id: String,
    pub app_name: String,
    pub pid: u32,
    pub volume_pct: u8,
    pub muted: bool,
}

pub fn clamp_volume(pct: i32) -> u8 {
    pct.clamp(0, 100) as u8
}

pub fn list_sessions() -> Result<Vec<AudioSession>, String> {
    #[cfg(windows)]
    {
        windows::list_sessions_win()
    }
    #[cfg(not(windows))]
    {
        linux::list_sessions_lin()
    }
}

pub fn set_session_volume(id: &str, pct: u8) -> Result<(), String> {
    let pct = clamp_volume(pct as i32);
    #[cfg(windows)]
    {
        windows::set_volume_win(id, pct)
    }
    #[cfg(not(windows))]
    {
        linux::set_volume_lin(id, pct)
    }
}

pub fn set_session_mute(id: &str, muted: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        windows::set_mute_win(id, muted)
    }
    #[cfg(not(windows))]
    {
        linux::set_mute_lin(id, muted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_volume_to_0_100() {
        assert_eq!(clamp_volume(-10), 0);
        assert_eq!(clamp_volume(45), 45);
        assert_eq!(clamp_volume(150), 100);
    }
}
