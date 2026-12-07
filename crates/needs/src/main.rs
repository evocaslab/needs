//! `needs`: the binary. Runs [`needs::cli::run`] on this machine and exits with its code.

use std::process::ExitCode;

use needs::host::RealHost;

fn main() -> ExitCode {
    let mut out = std::io::stdout().lock();
    let mut err = std::io::stderr().lock();
    match needs::cli::run(std::env::args_os(), &RealHost, &mut out, &mut err) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            use std::io::Write as _;
            // stderr is the last place to report to; a failure to write there has nowhere to go.
            drop(writeln!(err, "needs: {error}"));
            ExitCode::from(1)
        }
    }
}
