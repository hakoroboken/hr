use std::process::ExitCode;

fn main() -> ExitCode {
    hr::run(std::env::args().skip(1).collect())
}
