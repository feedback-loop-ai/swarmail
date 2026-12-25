//! The REST interface, and what both interfaces have in common: who the caller is, and the one form
//! of each answer.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{DefaultBodyLimit, FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use code_gateway_core::{Answer, Connection};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::Tokens;
use crate::mcp;
use crate::worker::{Asked, Line};

/// The header with the caller's permission: the JSON list of signed grants. It is no argument of a
/// tool, so an agent's model never sees it.
const PERMISSION: &str = "handfest-permission";
/// The longest accepted body in bytes. The arguments of a tool are short.
const MAX_BODY: usize = 16 * 1024;

pub struct App {
    pub line: Line,
    pub tokens: Tokens,
}

type Shared = Arc<App>;

pub fn router(app: App) -> Router {
    Router::new()
        .route(
            "/v1/mailboxes/{mailbox}/messages/{message}/code",
            get(read).head(no_head),
        )
        .route("/v1/mailboxes/{mailbox}/wait", post(wait))
        .route("/mcp", post(mcp::serve))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(Arc::new(app))
}

/// Without this a `HEAD` would run the read, use up the permission and give no code.
async fn no_head() -> impl IntoResponse {
    (StatusCode::METHOD_NOT_ALLOWED, [(header::ALLOW, "GET")])
}

/// A caller whose token is right. The body of a request is read after this.
pub struct By(pub Connection);

impl FromRequestParts<Shared> for By {
    type Rejection = StatusCode;

    async fn from_request_parts(parts: &mut Parts, app: &Shared) -> Result<Self, StatusCode> {
        // A browser names the page that asks. No page is a caller here.
        if parts.headers.contains_key(header::ORIGIN) {
            return Err(StatusCode::FORBIDDEN);
        }
        let one = |name: &str| {
            let mut values = parts.headers.get_all(name).iter();
            let value = values.next()?.to_str().ok()?;
            values.next().is_none().then_some(value)
        };
        let token = one("authorization").and_then(|value| value.strip_prefix("Bearer "));
        let caller = token.and_then(|token| app.tokens.caller(token));
        let caller = caller.ok_or(StatusCode::UNAUTHORIZED)?.to_string();
        // Without a permission the authority refuses, and records it like every other refusal.
        let permission = one(PERMISSION).unwrap_or_default().to_string();
        Ok(Self(Connection { caller, permission }))
    }
}

/// The one body of each answer, on both interfaces.
pub fn body(answer: &Answer) -> Value {
    match answer {
        Answer::Code { message, code } => {
            json!({"outcome": "code", "message": message.as_str(), "code": code.as_str()})
        }
        Answer::Refused => json!({"outcome": "refused"}),
        Answer::Unavailable => json!({"outcome": "unavailable"}),
        Answer::BadRequest => json!({"outcome": "bad_request"}),
        Answer::Ended => json!({"outcome": "ended"}),
    }
}

fn response(answer: &Answer) -> Response {
    let status = match answer {
        Answer::Code { .. } | Answer::Ended => StatusCode::OK,
        Answer::Refused => StatusCode::FORBIDDEN,
        Answer::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        Answer::BadRequest => StatusCode::BAD_REQUEST,
    };
    let headers = [(header::CACHE_CONTROL, "no-store")];
    (status, headers, Json(body(answer))).into_response()
}

async fn read(
    State(app): State<Shared>,
    By(connection): By,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let Ok(Path((mailbox, message))) = path else {
        return response(&Answer::BadRequest);
    };
    let asked = Asked::Read { mailbox, message };
    response(&app.line.ask(connection, asked).await)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Terms {
    timeout_seconds: u64,
}

async fn wait(
    State(app): State<Shared>,
    By(connection): By,
    path: Result<Path<String>, PathRejection>,
    terms: Result<Query<Terms>, QueryRejection>,
) -> Response {
    let (Ok(Path(mailbox)), Ok(Query(terms))) = (path, terms) else {
        return response(&Answer::BadRequest);
    };
    let timeout = Duration::from_secs(terms.timeout_seconds);
    let asked = Asked::Wait { mailbox, timeout };
    response(&app.line.ask(connection, asked).await)
}
