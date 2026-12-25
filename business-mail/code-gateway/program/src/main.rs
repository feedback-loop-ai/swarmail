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
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

/// How long a caller may take to send the head of its request, and then as long again for the body.
const SEND_TIME: Duration = Duration::from_secs(5);
/// How much longer than the longest wait a request may take. It is then answered `unavailable`,
/// however many stand before it. Of these a wait may take five.
const GRACE: Duration = Duration::from_secs(8);
/// How much longer than the longest wait a connection may last.
const CLOSE: Duration = Duration::from_secs(10);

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
        let longest = config.limits.longest_wait + CLOSE;
        accept(&listener, router, config.max_connections, longest).await
    })
}

/// Serves at most so many connections at once, each for one request and for no longer than `longest`.
/// Further ones wait for a place, so nobody can use up the open files that the ledger needs.
async fn accept(
    listener: &TcpListener,
    router: Router,
    connections: usize,
    longest: Duration,
) -> Result<(), String> {
    let places = Arc::new(Semaphore::new(connections));
    loop {
        let place = places.clone().acquire_owned().await;
        let place = place.map_err(|error| error.to_string())?;
        let stream = match listener.accept().await {
            Ok((stream, _)) => stream,
            Err(error) => {
                eprintln!("code-gateway: accept: {error}");
                sleep(CLOSE / 50).await;
                continue;
            }
        };
        let service = TowerToHyperService::new(router.clone());
        let mut http = http1::Builder::new();
        http.timer(TokioTimer::new())
            .header_read_timeout(SEND_TIME)
            .keep_alive(false);
        let connection = http.serve_connection(TokioIo::new(stream), service);
        tokio::spawn(async move {
            // What fails here is a caller who sent no request or has gone.
            let _ = timeout(longest, connection).await;
            drop(place);
        });
    }
}
