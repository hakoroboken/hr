mod args;
mod cmake;
mod help;
pub mod log;
mod node;
mod package_xml;
mod pkg;

use args::Command;
use std::process::ExitCode;

pub fn run(args: Vec<String>) -> ExitCode {
    let distro = std::env::var("ROS_DISTRO").unwrap_or_default();
    let result = args::parse(&args, &distro).and_then(|command| match command {
        Command::Help => {
            print!("{}", help::HELP);
            Ok(())
        }
        Command::Version => {
            println!("hr {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Command::Pkg(config) => pkg::create(&config),
    });

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            log_err!("{message}");
            ExitCode::FAILURE
        }
    }
}
