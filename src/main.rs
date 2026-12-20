use std::{env, process::ExitCode};

const HELP: &str = "DramaX — classical ciphers and digest verification

Usage: dramax [OPTIONS]

Options:
  -h, --help     Print help
  -V, --version  Print version";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, None) => println!("{HELP}"),
        (Some(flag), None) if flag == "--help" || flag == "-h" => println!("{HELP}"),
        (Some(flag), None) if flag == "--version" || flag == "-V" => {
            println!("dramax {}", env!("CARGO_PKG_VERSION"));
        }
        _ => {
            eprintln!("Invalid arguments. Run `dramax --help` for usage.");
            return ExitCode::from(2);
        }
    }

    ExitCode::SUCCESS
}
