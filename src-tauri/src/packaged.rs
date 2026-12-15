use std::ffi::OsString;
use std::process::Command;

const ENGINE: &str = if cfg!(windows) { "formvfx-engine.exe" } else { "formvfx-engine" };

const CLI: [&str; 10] = ["exec", "batch", "commands", "describe", "state", "frame", "render", "extensions", "extension", "plugins"];

pub fn command_line() -> Option<i32> {
    let mut args = std::env::args_os().skip(1);
    let first = args.next()?;
    let rest: Vec<OsString> = args.collect();
    match first.to_str()? {
        "mcp" => Some(hand_over(vec![OsString::from("--mcp")], rest)),
        "--version" | "version" => {
            println!("formvfx {}", env!("CARGO_PKG_VERSION"));
            Some(0)
        }
        verb if CLI.contains(&verb) => Some(hand_over(vec![OsString::from("--cli"), first.clone()], rest)),
        _ => None,
    }
}

fn engine() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    [dir.join(ENGINE), dir.join("../Resources").join(ENGINE)].into_iter().find(|p| p.is_file())
}

fn hand_over(mode: Vec<OsString>, rest: Vec<OsString>) -> i32 {
    let Some(program) = engine() else {
        eprintln!("formvfx: the engine ({ENGINE}) is not beside this program, so formvfx cannot answer on the command line. Reinstall FormVFX.");
        return 1;
    };
    let mut command = Command::new(program);
    command.args(mode).args(rest);
    if let Ok(exe) = std::env::current_exe() {
        command.env("FORMVFX_LAUNCHER", exe);
    }
    if let Ok(here) = std::env::current_dir() {
        command.env("FORMVFX_CALLER_DIR", here);
    }
    run(command)
}

#[cfg(unix)]
fn run(mut command: Command) -> i32 {
    use std::os::unix::process::CommandExt;
    let err = command.exec();
    eprintln!("formvfx: the engine could not start: {err}");
    1
}

#[cfg(not(unix))]
fn run(mut command: Command) -> i32 {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    match command.status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(err) => {
            eprintln!("formvfx: the engine could not start: {err}");
            1
        }
    }
}
