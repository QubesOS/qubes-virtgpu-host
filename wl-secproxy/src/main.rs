use std::process::Command;

use wl_secproxy::{BgColor, SecProxyConfig, run_standalone};
use wl_proxy::simple::SimpleCommandExt;

fn print_usage() {
    eprintln!(
        "Usage: wl-secproxy [--background #rrggbbaa] [--thickness N] [--] PROGRAM [ARGS...]\n\
         \n\
         A Wayland proxy providing window decorations to distinguish security domains.\n\
         \n\
         Options:\n\
         \x20 --background COLOR  Decoration background color as #rrggbbaa (default: #8ff0a4fa)\n\
         \x20 --thickness N       Decoration border thickness in pixels (default: 4)\n\
         \x20 -h, --help          Print this help"
    );
}

fn parse_args() -> Result<(SecProxyConfig, Vec<String>), String> {
    let mut config = SecProxyConfig::default();
    let mut program: Vec<String> = Vec::new();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage();
                std::process::exit(0);
            }
            "--background" => {
                let val = args
                    .next()
                    .ok_or("--background requires a value")?;
                config.background = BgColor::from_hex(&val).map_err(|e| e.to_string())?;
            }
            "--thickness" => {
                let val = args.next().ok_or("--thickness requires a value")?;
                config.thickness = val
                    .parse()
                    .map_err(|_| format!("invalid thickness: {val:?}"))?;
            }
            "--" => {
                program.extend(args);
                break;
            }
            _ if arg.starts_with("--background=") => {
                let val = &arg["--background=".len()..];
                config.background = BgColor::from_hex(val).map_err(|e| e.to_string())?;
            }
            _ if arg.starts_with("--thickness=") => {
                let val = &arg["--thickness=".len()..];
                config.thickness = val
                    .parse()
                    .map_err(|_| format!("invalid thickness: {val:?}"))?;
            }
            _ if program.is_empty() && !arg.starts_with('-') => {
                program.push(arg);
                program.extend(args);
                break;
            }
            _ => return Err(format!("unknown argument: {arg:?}")),
        }
    }

    if program.is_empty() {
        return Err("no program specified".to_string());
    }
    Ok((config, program))
}

fn main() {
    env_logger::builder().parse_default_env().init();

    let (config, program) = match parse_args() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            print_usage();
            std::process::exit(1);
        }
    };

    let result = run_standalone(config, |server| {
        Command::new(&program[0])
            .args(&program[1..])
            .with_wayland_display(server.display())
            .spawn_and_forward_exit_code()
            .expect("failed to spawn program");
    });

    if let Err(e) = result {
        eprintln!("fatal: {e}");
        std::process::exit(1);
    }
}
