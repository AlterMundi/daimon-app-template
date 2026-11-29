//! Typed domain core for a daimon app.
//!
//! This crate performs no IO: it does not read files, open sockets, spawn
//! processes or write to stdout/stderr. The CLI (`app-cli`) and MCP
//! (`app-mcp`) surfaces are thin adapters over the single action table
//! defined here, so adding one entry to [`ACTIONS`] makes the new action
//! appear as both a CLI subcommand and an MCP tool.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Input for the example `ping` action.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingInput {
    /// Optional message to echo back. Defaults to `"ping"` when omitted.
    #[serde(default)]
    pub message: Option<String>,
}

/// Typed result of the example `ping` action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PingOutput {
    /// Name of the action that produced this result.
    pub action: String,
    /// Always `true` for a successful ping.
    pub pong: bool,
    /// The echoed message.
    pub message: String,
}

/// Errors returned by the domain core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreError {
    /// No action with the requested name exists in [`ACTIONS`].
    UnknownAction(String),
    /// The supplied input did not match the action's typed input.
    InvalidInput(String),
    /// A typed result could not be encoded.
    InvalidOutput(String),
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownAction(name) => write!(f, "unknown action: {name}"),
            Self::InvalidInput(detail) => write!(f, "invalid input: {detail}"),
            Self::InvalidOutput(detail) => write!(f, "invalid output: {detail}"),
        }
    }
}

impl std::error::Error for CoreError {}

/// Handler signature shared by every action.
pub type ActionHandler = fn(&Value) -> Result<Value, CoreError>;

/// Schema provider signature shared by every action.
pub type SchemaProvider = fn() -> Value;

/// One entry in the shared action table.
#[derive(Debug, Clone, Copy)]
pub struct ActionDef {
    /// Action name; used as the CLI subcommand and the MCP tool name.
    pub name: &'static str,
    /// Human-readable description shown in CLI help and `tools/list`.
    pub description: &'static str,
    /// Provider for the JSON Schema describing this action's input.
    pub input_schema: SchemaProvider,
    /// Typed handler invoked by both surfaces.
    pub handler: ActionHandler,
}

/// The single action table shared by the CLI and MCP surfaces.
///
/// To add an action: define its typed input/output, write a handler and a
/// schema provider, and append one entry here. Do not add per-surface
/// registrations; both adapters enumerate this table.
pub const ACTIONS: &[ActionDef] = &[ActionDef {
    name: "ping",
    description: "Health check that echoes an optional message.",
    input_schema: ping_input_schema,
    handler: ping_handler,
}];

/// Returns the shared action table.
pub fn list_actions() -> &'static [ActionDef] {
    ACTIONS
}

/// Looks up one action by name.
pub fn find_action(name: &str) -> Option<&'static ActionDef> {
    ACTIONS.iter().find(|action| action.name == name)
}

/// Invokes an action by name with a JSON input value.
///
/// A JSON `null` input is treated as an empty object, which matches how
/// MCP clients omit optional arguments.
///
/// # Errors
///
/// Returns [`CoreError::UnknownAction`] when `name` is not in the table and
/// [`CoreError::InvalidInput`] when `input` fails typed decoding.
pub fn invoke_action(name: &str, input: &Value) -> Result<Value, CoreError> {
    let action = find_action(name).ok_or_else(|| CoreError::UnknownAction(name.to_owned()))?;
    let empty = json!({});
    let effective = if input.is_null() { &empty } else { input };
    (action.handler)(effective)
}

/// Runs the typed `ping` action.
pub fn ping(input: PingInput) -> PingOutput {
    PingOutput {
        action: "ping".to_owned(),
        pong: true,
        message: input.message.unwrap_or_else(|| "ping".to_owned()),
    }
}

/// JSON Schema for [`PingInput`].
fn ping_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "message": { "type": "string" }
        },
        "additionalProperties": false
    })
}

/// JSON adapter for [`ping`].
fn ping_handler(input: &Value) -> Result<Value, CoreError> {
    let typed: PingInput = serde_json::from_value(input.clone())
        .map_err(|err| CoreError::InvalidInput(err.to_string()))?;
    serde_json::to_value(ping(typed)).map_err(|err| CoreError::InvalidOutput(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_defaults_to_ping_message() {
        let output = ping(PingInput::default());
        assert_eq!(output.action, "ping");
        assert!(output.pong);
        assert_eq!(output.message, "ping");
    }

    #[test]
    fn ping_echoes_supplied_message() {
        let output = ping(PingInput {
            message: Some("hello".to_owned()),
        });
        assert_eq!(output.message, "hello");
        assert!(output.pong);
    }

    #[test]
    fn action_table_contains_ping() {
        let action = find_action("ping").expect("ping must be registered");
        assert_eq!(action.name, "ping");
        assert!(!action.description.is_empty());
        assert_eq!(list_actions().len(), 1);
    }

    #[test]
    fn invoke_ping_round_trips_typed_result() {
        let value = invoke_action("ping", &json!({ "message": "via-table" }))
            .expect("ping dispatch must succeed");
        let output: PingOutput =
            serde_json::from_value(value).expect("dispatch result must decode as PingOutput");
        assert_eq!(output.message, "via-table");
        assert!(output.pong);
    }

    #[test]
    fn invoke_ping_accepts_null_input() {
        let value = invoke_action("ping", &Value::Null).expect("null input must succeed");
        let output: PingOutput =
            serde_json::from_value(value).expect("dispatch result must decode as PingOutput");
        assert_eq!(output.message, "ping");
    }

    #[test]
    fn invoke_rejects_unknown_action() {
        let error = invoke_action("nope", &json!({})).expect_err("unknown action must fail");
        assert_eq!(error, CoreError::UnknownAction("nope".to_owned()));
    }

    #[test]
    fn invoke_rejects_mistyped_input() {
        let error =
            invoke_action("ping", &json!({ "message": 42 })).expect_err("mistyped input must fail");
        assert!(matches!(error, CoreError::InvalidInput(_)));
    }

    #[test]
    fn ping_schema_is_an_object_schema() {
        let action = find_action("ping").expect("ping must be registered");
        let schema = (action.input_schema)();
        assert_eq!(schema["type"], json!("object"));
    }
}
