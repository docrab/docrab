mod cli;

use std::process::ExitCode;

use clap::Parser;
use cli::App;

fn main() -> ExitCode {
    let app = match App::try_parse() {
        Ok(app) => app,
        Err(message) => {
            let _ = message.print();
            return ExitCode::from(message.exit_code() as u8);
        }
    };

    match app.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
