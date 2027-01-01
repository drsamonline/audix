#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod core;
mod ui;

use std::process::ExitCode;

#[cfg(windows)]
fn attach_parent_console() {
    extern "system" {
        fn AttachConsole(dwProcessId: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || (args.len() == 1 && args[0] == "--gui") {
        if let Err(e) = ui::run_gui() {
            eprintln!("GUI error: {e}");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }

    #[cfg(windows)]
    attach_parent_console();

    cli::run(&args)
}
