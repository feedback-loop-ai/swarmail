//! The MCP interface: JSON-RPC over HTTP without sessions. It has two tools and answers each call
//! with one JSON reply.

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{FromRequest, Request, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use code_gateway_core::{Answer, Connection};
use serde::de::IgnoredAny;
use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;
use serde_json::{Value, json};
use tokio::time::timeout;

use crate::SEND_TIME;
use crate::http::{App, By, body};
use crate::worker::{Asked, Line};

/// The accepted protocol versions, the preferred one first.
const VERSIONS: [&str; 2] = ["2025-06-18", "2025-03-26"];
const INVALID_REQUEST: i64 = -32600;
const NO_METHOD: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const PARSE_ERROR: i64 = -32700;

#[derive(Deserialize)]
struct Message<'a> {
    jsonrpc: String,
    /// None in a notification alone. A null is an ID, and not an accepted one.
    #[serde(default, deserialize_with = "present")]
    id: Option<Value>,
    method: String,
    #[serde(borrow)]
    params: Option<&'a RawValue>,
}

/// The parameters of a call. A client may add others, such as `_meta`.
#[derive(Deserialize)]
struct Call<'a> {
    name: String,
    #[serde(borrow)]
    arguments: Option<&'a RawValue>,
}

/// Reads one JSON object. The derived readers would take a list of the values as well.
fn object<'a, T: Deserialize<'a>>(text: &'a str) -> Option<T> {
    let text = text.trim_ascii_start();
    text.starts_with('{')
        .then(|| serde_json::from_str(text).ok())?
}

fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadArguments {
    mailbox: String,
    message: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WaitArguments {
    mailbox: String,
    timeout_seconds: u64,
}

/// The whole body, if it came in time. A caller who sends half a body would keep its connection.
pub struct Sent(Bytes);

impl<S: Send + Sync> FromRequest<S> for Sent {
    type Rejection = Response;

    async fn from_request(request: Request, state: &S) -> Result<Self, Response> {
        match timeout(SEND_TIME, Bytes::from_request(request, state)).await {
            Ok(body) => body.map(Self).map_err(IntoResponse::into_response),
            Err(_) => Err(StatusCode::REQUEST_TIMEOUT.into_response()),
        }
    }
}

pub async fn serve(State(app): State<Arc<App>>, By(connection): By, Sent(text): Sent) -> Response {
    let text = str::from_utf8(&text).unwrap_or_default();
    if serde_json::from_str::<IgnoredAny>(text).is_err() {
        return failed(&Value::Null, PARSE_ERROR, "not JSON");
    }
    let message = object::<Message>(text);
    let Some(message) = message.filter(|message| message.jsonrpc == "2.0") else {
        return failed(
            &Value::Null,
            INVALID_REQUEST,
            "not one JSON-RPC 2.0 message",
        );
    };
    // A notification. This server needs none of them.
    let Some(id) = message.id else {
        return StatusCode::ACCEPTED.into_response();
    };
    if !(id.is_string() || id.is_number()) {
        return failed(
            &Value::Null,
            INVALID_REQUEST,
            "the id is no string or number",
        );
    }
    let params = message.params.map_or("{}", RawValue::get);
    let result = match message.method.as_str() {
        "initialize" => initialize(params),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => match call(&app.line, connection, params).await {
            Some(answer) => shown(&answer),
            None => return failed(&id, INVALID_PARAMS, "no such tool"),
        },
        _ => return failed(&id, NO_METHOD, "no such method"),
    };
    reply(&json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn initialize(params: &str) -> Value {
    let params: Value = serde_json::from_str(params).unwrap_or_default();
    let asked = params["protocolVersion"].as_str();
    let known = VERSIONS.iter().find(|version| asked == Some(version));
    json!({
        "protocolVersion": known.unwrap_or(&VERSIONS[0]),
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "code-gateway", "version": env!("CARGO_PKG_VERSION")},
    })
}

/// Runs one tool, or gives none if there is no tool with this name.
async fn call(line: &Line, connection: Connection, params: &str) -> Option<Answer> {
    let Call { name, arguments } = object(params)?;
    let arguments = arguments.map_or("{}", RawValue::get);
    let asked = match name.as_str() {
        "read_code" => object(arguments)
            .map(|ReadArguments { mailbox, message }| Asked::Read { mailbox, message }),
        "wait_for_code" => object(arguments).map(|terms: WaitArguments| Asked::Wait {
            mailbox: terms.mailbox,
            timeout: Duration::from_secs(terms.timeout_seconds),
        }),
        _ => return None,
    };
    let Some(asked) = asked else {
        return Some(Answer::BadRequest);
    };
    Some(line.ask(connection, asked).await)
}

fn shown(answer: &Answer) -> Value {
    let failed = !matches!(answer, Answer::Code { .. } | Answer::Ended);
    json!({"content": [{"type": "text", "text": body(answer).to_string()}], "isError": failed})
}

fn tools() -> Value {
    let mailbox = json!({"type": "string", "description": "The name of the mailbox."});
    json!([
        {
            "name": "read_code",
            "description": "Read the one login code of one message, if your permission covers it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mailbox": mailbox,
                    "message": {"type": "string", "description": "The ID of the message."},
                },
                "required": ["mailbox", "message"],
                "additionalProperties": false,
            },
        },
        {
            "name": "wait_for_code",
            "description": "Wait for the next login code that arrives in a mailbox. Start it before \
                you ask for the code to be sent. The outcome is `ended` if none came in time.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mailbox": mailbox,
                    "timeout_seconds": {"type": "integer", "minimum": 1},
                },
                "required": ["mailbox", "timeout_seconds"],
                "additionalProperties": false,
            },
        },
    ])
}

fn failed(id: &Value, code: i64, message: &str) -> Response {
    reply(&json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}))
}

fn reply(message: &Value) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(message)).into_response()
}
