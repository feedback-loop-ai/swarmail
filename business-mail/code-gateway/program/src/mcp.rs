//! The MCP interface: JSON-RPC over HTTP without sessions. It has two tools and answers each call
//! with one JSON reply.

use std::sync::Arc;
use std::time::Duration;

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use code_gateway_core::{Answer, Connection};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

use crate::http::{App, By, body};
use crate::worker::{Asked, Line};

/// The accepted protocol versions, the preferred one first.
const VERSIONS: [&str; 2] = ["2025-06-18", "2025-03-26"];
const INVALID_REQUEST: i64 = -32600;
const NO_METHOD: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const PARSE_ERROR: i64 = -32700;

#[derive(Deserialize)]
struct Message {
    jsonrpc: String,
    /// None in a notification alone. A null is an ID, and not an accepted one.
    #[serde(default, deserialize_with = "present")]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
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

pub async fn serve(State(app): State<Arc<App>>, By(connection): By, text: Bytes) -> Response {
    let Ok(value) = serde_json::from_slice::<Value>(&text) else {
        return failed(&Value::Null, PARSE_ERROR, "not JSON");
    };
    let message = serde_json::from_value::<Message>(value).ok();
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
    let result = match message.method.as_str() {
        "initialize" => initialize(&message.params),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => match call(&app.line, connection, &message.params).await {
            Some(answer) => shown(&answer),
            None => return failed(&id, INVALID_PARAMS, "no such tool"),
        },
        _ => return failed(&id, NO_METHOD, "no such method"),
    };
    reply(&json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

fn initialize(params: &Value) -> Value {
    let asked = params["protocolVersion"].as_str();
    let known = VERSIONS.iter().find(|version| asked == Some(version));
    json!({
        "protocolVersion": known.unwrap_or(&VERSIONS[0]),
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "code-gateway", "version": env!("CARGO_PKG_VERSION")},
    })
}

/// Runs one tool, or gives none if there is no tool with this name.
async fn call(line: &Line, connection: Connection, params: &Value) -> Option<Answer> {
    let arguments = params["arguments"].clone();
    let asked = match params["name"].as_str()? {
        "read_code" => serde_json::from_value(arguments)
            .map(|ReadArguments { mailbox, message }| Asked::Read { mailbox, message }),
        "wait_for_code" => {
            serde_json::from_value(arguments).map(|terms: WaitArguments| Asked::Wait {
                mailbox: terms.mailbox,
                timeout: Duration::from_secs(terms.timeout_seconds),
            })
        }
        _ => return None,
    };
    let Ok(asked) = asked else {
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
