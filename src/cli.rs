use crate::core::{clamp_volume, list_sessions, set_session_mute, set_session_volume};
use std::process::ExitCode;

pub fn run(args: &[String]) -> ExitCode {
    match args[0].as_str() {
        "list" => match list_sessions() {
            Ok(list) => {
                println!("{:<8} {:<24} {:<6} {}", "ID", "APP", "VOL%", "MUTED");
                for s in list {
                    println!(
                        "{:<8} {:<24} {:<6} {}",
                        s.id,
                        s.app_name,
                        format!("{}%", s.volume_pct),
                        if s.muted { "yes" } else { "no" }
                    );
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(1)
            }
        },
        "set" => {
            let (Some(app), Some(pct_s)) = (args.get(1), args.get(2)) else {
                eprintln!("Usage: audix set <app> <0..100>");
                return ExitCode::from(2);
            };
            let Ok(pct_raw) = pct_s.parse::<i32>() else {
                eprintln!("Invalid volume '{pct_s}'");
                return ExitCode::from(2);
            };
            let pct = clamp_volume(pct_raw);
            let q = app.to_ascii_lowercase();
            match list_sessions() {
                Ok(list) => {
                    let mut matched = 0;
                    for s in list {
                        if s.app_name.to_ascii_lowercase().contains(&q) || s.id == *app {
                            if let Err(e) = set_session_volume(&s.id, pct) {
                                eprintln!("{e}");
                            } else {
                                println!("Set {} (id={}) -> {}%", s.app_name, s.id, pct);
                                matched += 1;
                            }
                        }
                    }
                    if matched == 0 {
                        eprintln!("No audio session matching '{app}'.");
                        return ExitCode::from(1);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(1)
                }
            }
        }
        "mute" | "unmute" => {
            let mute = args[0] == "mute";
            let Some(app) = args.get(1) else {
                eprintln!("Usage: audix {} <app>", args[0]);
                return ExitCode::from(2);
            };
            let q = app.to_ascii_lowercase();
            match list_sessions() {
                Ok(list) => {
                    let mut matched = 0;
                    for s in list {
                        if s.app_name.to_ascii_lowercase().contains(&q) || s.id == *app {
                            if let Err(e) = set_session_mute(&s.id, mute) {
                                eprintln!("{e}");
                            } else {
                                println!(
                                    "{} {} (id={})",
                                    if mute { "Muted" } else { "Unmuted" },
                                    s.app_name,
                                    s.id
                                );
                                matched += 1;
                            }
                        }
                    }
                    if matched == 0 {
                        eprintln!("No audio session matching '{app}'.");
                        return ExitCode::from(1);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::from(1)
                }
            }
        }
        _ => {
            eprintln!("Usage: audix [--gui | list | set <app> <0..100> | mute <app> | unmute <app>]");
            ExitCode::from(2)
        }
    }
}
