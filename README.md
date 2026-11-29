# daimon-app-template

Local Rust template for daimon-built apps, following the Craft Anything
stack decisions recorded in
`~/Projects/.operations/compaii-goals/2026-11-29-default-app-stack.md`:

- a typed Rust core with no IO,
- every action exposed twice from **one** shared action table: as a CLI
  subcommand and as an MCP tool over stdio,
- typed results (serde types in, serde types out),
- workspace conventions: `rustfmt`, `clippy`, `cargo-deny`, an `xtask`
  crate, a secret-scanning git hook and GitHub Actions CI,
- A2UI as the only interface output — represented here by a placeholder
  `app-ui` crate until the versioned A2UI contract exists.

Upstream reference: `github.com/storytold/craft-anything` (MIT/Apache-2.0).
This template is written fresh from those conventions; it copies no code.
Licensed `MIT OR Apache-2.0` — add the canonical `LICENSE-MIT` and
`LICENSE-APACHE` texts before any publication beyond the local machine.

## Layout

```text
Cargo.toml                  workspace, shared deps, workspace lints
rust-toolchain.toml         stable toolchain with rustfmt + clippy
rustfmt.toml / clippy.toml  formatting and lint conventions
deny.toml                   cargo-deny policy (advisories, licences, sources)
crates/app-core/            typed domain, no IO, the single action table
crates/app-cli/             one subcommand per action (from the table)
crates/app-mcp/             one MCP tool per action (from the table), stdio
crates/app-ui/              placeholder; will emit A2UI, schema not yet fixed
xtask/                      fmt / layers / secrets workspace automation
.githooks/pre-commit        runs the secret scan and layer checks
scripts/secret-scan.sh      shell fallback for the secret scan
.github/workflows/ci.yml    fmt, clippy -D warnings, tests, deny, scans
```

## Start a new app from this template

1. Copy the template (local only; no remote is configured):

   ```sh
   cp -r ~/Projects/daimon-app-template ~/Projects/<my-app>
   cd ~/Projects/<my-app>
   rm -rf .git target
   git init
   ```

2. Rename the crates for the app (`app-core`, `app-cli`, `app-mcp`,
   `app-ui`), update each crate's `description`, the binary names and the
   MCP `serverInfo.name`, and set the git identity for CompAII-authored
   commits on ITACA:

   ```sh
   git config user.name "CompAII"
   git config user.email "compaii@itaca"
   ```

   Confirm the current CompAII identity with CompAII before the first
   commit if that identity has changed.

3. Enable the hooks (once per clone) and make the hook executable:

   ```sh
   git config core.hooksPath .githooks
   chmod +x .githooks/pre-commit scripts/secret-scan.sh
   ```

4. Add actions in `crates/app-core/src/lib.rs` only (see below), then run
   the full local gate before committing:

   ```sh
   cargo xtask fmt
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo xtask layers
   cargo xtask secrets
   sh scripts/secret-scan.sh
   cargo deny check   # requires cargo-deny; CI runs it on every push
   ```

## Add an action (appears in CLI and MCP automatically)

1. Define typed input/output structs in `app-core` with serde derives.
2. Write the typed function, a JSON `handler` adapter and an
   `input_schema` provider, following the `ping` example.
3. Append one `ActionDef` entry to `app_core::ACTIONS`.
4. Add unit tests next to the action in `app-core`.

No registration is needed in `app-cli` or `app-mcp`: the CLI builds its
subcommands from the table and MCP `tools/list` is generated from it.
Example, once an action `ping` exists:

```sh
cargo run -p app-cli -- ping --json '{"message":"hi"}'
# {"action":"ping","message":"hi","pong":true}  (pretty-printed)

printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"ping","arguments":{"message":"hi"}}}' \
  | cargo run -p app-mcp
```

## The example action: `ping`

`ping` takes an optional `message` string and returns the typed
`PingOutput { action, pong, message }`. It is covered by tests in
`app-core` (typed behaviour and table dispatch), `app-cli` (subcommand,
`--list`, error paths) and `app-mcp` (`tools/list`, `tools/call`,
`initialize`, notifications and unknown methods).

## A2UI placeholder

`app-ui` intentionally defines no A2UI message types. The A2UI schema and
version will be fixed as a contract by the interface refactor; this crate
will implement exactly that contract, with egui as the native renderer and
the existing HTML renderer on the web. Do not invent a schema here.

## Conventions enforced

- `app-core` performs no IO (checked by `cargo xtask layers`): no
  filesystem, network or process APIs and no printing. Surfaces do IO.
- `app-cli` and `app-mcp` depend on `app-core` and never on each other.
- No hardcoded paths or credentials; secrets are rejected by
  `cargo xtask secrets`, `scripts/secret-scan.sh`, the pre-commit hook
  and CI.
- CI runs format check, `clippy -- -D warnings`, the test suite,
  `cargo-deny` and both secret scans.
