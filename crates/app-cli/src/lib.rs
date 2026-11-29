//! Command-line surface for a daimon app.
//!
//! Every subcommand is generated from the shared action table in
//! `app_core::ACTIONS`; this crate registers no actions of its own.
//! Results are printed as pretty JSON on stdout so daimons and scripts can
//! consume them without parsing prose.

use app_core::{find_action, invoke_action, list_actions};
use serde_json::{json, Value};

/// Error rendered by the CLI when execution fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError {
    /// Human-readable error detail.
    pub message: String,
    /// Process exit code the binary should use for this failure.
    pub exit_code: i32,
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for CliError {}

/// Builds the usage text from the shared action table.
pub fn usage() -> String {
    let mut text = String::from(
        "Usage: app-cli <action> [--json '<input>']\n\
         \n\
         Actions (from the shared app-core action table):\n",
    );
    for action in list_actions() {
        text.push_str("  ");
        text.push_str(action.name);
        text.push_str("  ");
        text.push_str(action.description);
        text.push('\n');
    }
    text.push_str(
        "\nOptions:\n  --json '<input>'  JSON object passed to the action (default: {})\n  \
         --list            Print the action table as JSON\n  \
         -h, --help        Show this help\n",
    );
    text
}

/// Executes one CLI invocation and returns the text to print on stdout.
///
/// `args` excludes the program name.
///
/// # Errors
///
/// Returns [`CliError`] for unknown actions, malformed `--json` input or a
/// domain error reported by `app-core`.
pub fn execute(args: &[String]) -> Result<String, CliError> {
    let first = args.first().map(String::as_str);
    match first {
        None | Some("-h") | Some("--help") | Some("help") => Ok(usage()),
        Some("--list") => {
            let table: Vec<Value> = list_actions()
                .iter()
                .map(|action| {
                    json!({
                        "name": action.name,
                        "description": action.description,
                        "inputSchema": (action.input_schema)(),
                    })
                })
                .collect();
            serde_json::to_string_pretty(&table).map_err(|err| CliError {
                message: err.to_string(),
                exit_code: 1,
            })
        }
        Some(name) => {
            if find_action(name).is_none() {
                return Err(CliError {
                    message: format!("unknown action: {name}\n\n{}", usage()),
                    exit_code: 2,
                });
            }
            let input = parse_json_flag(&args[1..])?;
            let value = invoke_action(name, &input).map_err(|err| CliError {
                message: err.to_string(),
                exit_code: 1,
            })?;
            serde_json::to_string_pretty(&value).map_err(|err| CliError {
                message: err.to_string(),
                exit_code: 1,
            })
        }
    }
}

/// Extracts the `--json` argument, defaulting to an empty object.
fn parse_json_flag(args: &[String]) -> Result<Value, CliError> {
    if args.is_empty() {
        return Ok(json!({}));
    }
    if args.len() == 2 && args[0] == "--json" {
        return serde_json::from_str(&args[1]).map_err(|err| CliError {
            message: format!("invalid --json input: {err}"),
            exit_code: 2,
        });
    }
    Err(CliError {
        message: format!("unrecognized arguments: {}\n\n{}", args.join(" "), usage()),
        exit_code: 2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    #[test]
    fn help_lists_ping_from_shared_table() {
        let text = execute(&args(&["--help"])).expect("help must succeed");
        assert!(text.contains("ping"));
        assert!(text.contains("Health check"));
    }

    #[test]
    fn list_renders_shared_table_as_json() {
        let text = execute(&args(&["--list"])).expect("list must succeed");
        let table: Value = serde_json::from_str(&text).expect("list output must be JSON");
        assert_eq!(table[0]["name"], json!("ping"));
    }

    #[test]
    fn ping_subcommand_prints_typed_result() {
        let text = execute(&args(&["ping", "--json", "{\"message\":\"cli\"}"]))
            .expect("ping subcommand must succeed");
        let value: Value = serde_json::from_str(&text).expect("ping output must be JSON");
        assert_eq!(value["action"], json!("ping"));
        assert_eq!(value["pong"], json!(true));
        assert_eq!(value["message"], json!("cli"));
    }

    #[test]
    fn ping_subcommand_defaults_to_empty_input() {
        let text = execute(&args(&["ping"])).expect("bare ping must succeed");
        let value: Value = serde_json::from_str(&text).expect("ping output must be JSON");
        assert_eq!(value["message"], json!("ping"));
    }

    #[test]
    fn unknown_subcommand_is_an_error() {
        let error = execute(&args(&["nope"])).expect_err("unknown action must fail");
        assert_eq!(error.exit_code, 2);
        assert!(error.message.contains("unknown action"));
    }

    #[test]
    fn malformed_json_is_an_error() {
        let error = execute(&args(&["ping", "--json", "{"])).expect_err("malformed JSON must fail");
        assert_eq!(error.exit_code, 2);
    }
}
