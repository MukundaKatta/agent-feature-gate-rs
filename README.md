# agent-feature-gate

Feature flags and capability gates for AI agent tool access, written in Rust.

`agent-feature-gate` lets you enable or disable agent capabilities at runtime
without code changes. It is useful for controlling which tools an LLM agent is
allowed to call, gating experimental features, and enforcing a set of required
capabilities before a task runs.

## Features

- **Runtime feature flags** — enable, disable, or toggle named capabilities on the fly.
- **Default modes** — choose `permissive()` (unknown flags default enabled) or
  `restrictive()` (unknown flags default disabled, the default behavior).
- **Bulk operations** — enable or disable several features at once with
  `enable_all` / `disable_all`.
- **Tool filtering** — pass a list of tool names through `filter_enabled` to get
  back only those that are currently enabled.
- **Requirement checks** — use `check_required` to find missing capabilities
  before running a task.
- **Optional metadata** — attach a description (and arbitrary JSON via `serde_json`)
  to any feature.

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

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable_all(&["web_search", "fetch_url"]);
gate.disable("code_execution");

// Only the enabled tools are returned.
let allowed = gate.filter_enabled(&["web_search", "fetch_url", "code_execution"]);
assert_eq!(allowed, vec!["web_search", "fetch_url"]);
```

### Checking required capabilities

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable("web_search");

let missing = gate.check_required(&["web_search", "code_execution"]);
assert_eq!(missing, vec!["code_execution"]);
```

### Default modes

```rust
use agent_feature_gate::FeatureGate;

// Unknown flags default to enabled.
let permissive = FeatureGate::permissive();
assert!(permissive.is_enabled("anything"));

// Unknown flags default to disabled (this is also what `new()` gives you).
let restrictive = FeatureGate::restrictive();
assert!(!restrictive.is_enabled("anything"));
```

## API overview

| Method | Description |
| --- | --- |
| `new()` / `restrictive()` | Gate where unknown flags default to disabled. |
| `permissive()` | Gate where unknown flags default to enabled. |
| `enable(name)` / `disable(name)` | Set a single feature's state. |
| `toggle(name)` | Flip an existing feature's state. |
| `enable_all(&[..])` / `disable_all(&[..])` | Set several features at once. |
| `describe(name, desc)` | Attach a human-readable description. |
| `is_enabled(name)` | Check whether a feature is enabled. |
| `enabled_names()` / `disabled_names()` | List feature names by state. |
| `filter_enabled(&[..])` | Keep only the enabled tools from a list. |
| `check_required(&[..])` | Return required features that are not enabled. |
| `feature_count()` | Number of registered features. |

## Tech stack

- **Language:** Rust (edition 2021)
- **Dependencies:** [`serde_json`](https://crates.io/crates/serde_json) for optional
  feature metadata.

## Building and testing

```sh
cargo build
cargo test
```

## License

Licensed under the [MIT](https://opensource.org/licenses/MIT) license.
