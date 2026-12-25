//! `code-gateway CONFIG` serves login codes on signed permissions, over REST and MCP.
//!
//! This is the one part that names both products: the authority is Handfest, and the mailboxes are
//! those of a Swarmail. Neither can be left out or exchanged by a setting (G-14).

mod config;
mod http;
mod mcp;
mod worker;

use std::path::Path;
use std::process::ExitCode;

use tokio::net::TcpListener;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(path), None) = (arguments.next(), arguments.next()) else {
        eprintln!("usage: code-gateway CONFIG");
        return ExitCode::from(2);
    };
    match serve(Path::new(&path)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("code-gateway: {error}");
            ExitCode::FAILURE
        }
    }
}

fn serve(path: &Path) -> Result<(), String> {
    let config = config::load(path)?;
    let line = worker::start(&config)?;
    let tokens = config.tokens;
    let runtime = tokio::runtime::Runtime::new().map_err(|error| error.to_string())?;
    runtime.block_on(async {
        let listener = TcpListener::bind(config.listen).await;
        let listener = listener.map_err(|error| format!("listen: {error}"))?;
        let address = listener.local_addr().map_err(|error| error.to_string())?;
        println!("code-gateway: listening on http://{address}");
        let router = http::router(http::App { line, tokens });
        let served = axum::serve(listener, router).await;
        served.map_err(|error| error.to_string())
    })
}
