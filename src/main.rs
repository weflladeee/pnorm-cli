mod error;
mod normalize;

use std::env;
use std::process::ExitCode;

use normalize::normalize;

fn usage() {
    eprintln!("usage: pnorm <path>");
}

fn main() -> ExitCode {
    let mut args = env::args_os();
    let _program = args.next();
    let Some(raw) = args.next() else {
        usage();
        return ExitCode::from(2);
    };

    if args.next().is_some() {
        usage();
        return ExitCode::from(2);
    }

    let Some(path) = raw.to_str() else {
        eprintln!("error: path is not valid UTF-8");
        return ExitCode::from(2);
    };

    match normalize(path) {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}
