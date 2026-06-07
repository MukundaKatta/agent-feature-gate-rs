# agent-feature-gate

[![CI](https://github.com/MukundaKatta/agent-feature-gate-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/MukundaKatta/agent-feature-gate-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)

Feature flags and capability gates for AI agent tool access, written in Rust.

`agent-feature-gate` lets you enable or disable agent capabilities at runtime
without code changes. It is useful for:

- controlling which tools an LLM agent is allowed to call,
- gating experimental features behind flags,
- toggling capabilities from environment variables, and
- enforcing a set of required capabilities before a task runs.

The whole library is a single in-memory `FeatureGate` registry with no async,
no global state, and one small dependency (`serde_json`).

## Features

- **Runtime feature flags** — `enable`, `disable`, `set`, and `toggle` named
  capabilities on the fly.
- **Default modes** — choose `permissive()` (unknown flags default to enabled)
  or `restrictive()` / `new()` (unknown flags default to disabled).
- **Bulk operations** — `enable_all` / `disable_all` several features at once.
- **Tool filtering** — pass a list of tool names through `filter_enabled` to get
  back only those that are currently enabled (input order preserved).
- **Requirement checks** — `check_required` returns the missing capabilities and
  `has_all` answers the yes/no form.
- **Metadata** — attach a description (`describe`) and arbitrary structured JSON
  (`set_metadata`) to any feature, and read them back with `description` /
  `metadata` / `get`.
- **Environment toggles** — `enable_from_env` resolves a flag from an
  environment variable using common truthy/falsy spellings.
- **Introspection** — `enabled_names`, `disabled_names`, `feature_count`,
  `is_registered`, and `to_json` to snapshot the whole registry.

## Installation

Add it to your `Cargo.toml`:

```toml
[dependencies]
agent-feature-gate = "0.1"
```

## Usage

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable("web_search");
gate.disable("code_execution");

assert!(gate.is_enabled("web_search"));
assert!(!gate.is_enabled("code_execution"));
```

### Filtering tool access for an agent

Given the tools a model requested, keep only the ones the gate permits:

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable_all(&["web_search", "fetch"]);
gate.disable("code_execution");

let requested = ["web_search", "code_execution", "fetch"];
assert_eq!(gate.filter_enabled(&requested), vec!["web_search", "fetch"]);
```

### Enforcing required capabilities before a run

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable("web_search");

let missing = gate.check_required(&["web_search", "code_execution"]);
assert_eq!(missing, vec!["code_execution".to_string()]);
assert!(!gate.has_all(&["web_search", "code_execution"]));
```

### Toggling features from the environment

`enable_from_env` accepts `1/true/yes/on` (case-insensitive) as truthy and
`0/false/no/off` as falsy. Unrecognized or unset values leave the gate
unchanged and return `None`.

```rust
use agent_feature_gate::FeatureGate;

std::env::set_var("AGENT_FG_WEB", "true");
let mut gate = FeatureGate::new();
assert_eq!(gate.enable_from_env("web_search", "AGENT_FG_WEB"), Some(true));
assert!(gate.is_enabled("web_search"));
std::env::remove_var("AGENT_FG_WEB");
```

### Attaching and reading metadata

```rust
use agent_feature_gate::FeatureGate;
use serde_json::json;

let mut gate = FeatureGate::new();
gate.enable("web_search");
gate.describe("web_search", "Allows the agent to query the web");
gate.set_metadata("web_search", json!({ "rate_limit": 10 }));

assert_eq!(gate.description("web_search"), Some("Allows the agent to query the web"));
assert_eq!(gate.metadata("web_search").unwrap()["rate_limit"], 10);
```

### Snapshotting the registry

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable("web_search");
gate.disable("code_execution");

let snapshot = gate.to_json();
assert_eq!(snapshot["web_search"]["enabled"], serde_json::json!(true));
assert_eq!(snapshot["code_execution"]["enabled"], serde_json::json!(false));
```

## API overview

| Method | Purpose |
| ------ | ------- |
| `new()` / `restrictive()` | Empty gate, unknown flags default to disabled |
| `permissive()` | Empty gate, unknown flags default to enabled |
| `enable` / `disable` / `set` / `toggle` | Change a single flag |
| `enable_all` / `disable_all` | Change several flags at once |
| `enable_from_env` | Resolve a flag from an environment variable |
| `is_enabled` / `is_registered` | Query a flag's state / registration |
| `describe` / `set_metadata` | Attach a description / JSON metadata |
| `description` / `metadata` / `get` | Read description / metadata / full record |
| `filter_enabled` | Keep only the enabled entries of a tool list |
| `check_required` / `has_all` | Verify required capabilities |
| `enabled_names` / `disabled_names` | Sorted lists of flag names |
| `remove` / `clear` | Drop one / all features |
| `feature_count` / `is_empty` | Size of the registry |
| `to_json` | Serialize the whole registry to JSON |

See the full rustdoc on [docs.rs](https://docs.rs/agent-feature-gate) (or run
`cargo doc --open` locally).

## Testing

```sh
cargo test
```

## License

Licensed under the [MIT License](./LICENSE).
