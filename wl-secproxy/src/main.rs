use std::process::Command;

use wl_proxy::simple::SimpleCommandExt;
use wl_secproxy::{SecProxyConfig, run_standalone};

fn print_usage() {
    eprintln!(
        "Usage: wl-secproxy [--] PROGRAM [ARGS...]\n\
         \n\
         A Wayland proxy providing window decorations to distinguish security domains.\n\
         \n\
         Configuration is read from the environment:\n\
         \x20 WL_SECPROXY_BACKGROUND  Decoration color as #rrggbbaa (default: #8ff0a4fa)\n\
         \x20 WL_SECPROXY_THICKNESS   Decoration border thickness in pixels (default: 4)\n\
         \n\
         Options:\n\
         \x20 -h, --help          Print this help"
    );
}

fn parse_args() -> Result<Vec<String>, String> {
    let mut args = std::env::args().skip(1);
    let Some(first) = args.next() else {
        return Err("no program specified".to_string());
    };
    let program: Vec<String> = match first.as_str() {
        "-h" | "--help" => {
            print_usage();
            std::process::exit(0);
        }
        "--" => args.collect(),
        _ if !first.starts_with('-') => std::iter::once(first).chain(args).collect(),
        _ => return Err(format!("unknown argument: {first:?}")),
    };
    if program.is_empty() {
        return Err("no program specified".to_string());
    }
    Ok(program)
}

fn main() {
    env_logger::builder().parse_default_env().init();

    let program = match parse_args() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            print_usage();
            std::process::exit(1);
        }
    };

    let config = SecProxyConfig::from_env().expect("failed to parse env vars");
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
