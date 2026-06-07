/*!
`agent-feature-gate`: feature flags and capability gates for AI agent tools.

Enable or disable agent capabilities at runtime without code changes. This is
useful for controlling which tools an LLM agent is allowed to call, gating
experimental features behind flags, and enforcing a set of required
capabilities before a task runs.

# Quick start

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable("web_search");
gate.disable("code_execution");
assert!(gate.is_enabled("web_search"));
assert!(!gate.is_enabled("code_execution"));
```

# Filtering the tools an agent may use

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable_all(&["web_search", "fetch"]);
gate.disable("code_execution");

let requested = ["web_search", "code_execution", "fetch"];
assert_eq!(gate.filter_enabled(&requested), vec!["web_search", "fetch"]);
```

# Attaching metadata

Each feature can carry a human-readable description and an arbitrary
`serde_json::Value` of structured metadata:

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
*/

use serde_json::Value;
use std::collections::HashMap;

/// A feature flag together with its optional metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct Feature {
    /// The unique name of the feature.
    pub name: String,
    /// Whether the feature is currently enabled.
    pub enabled: bool,
    /// An optional human-readable description.
    pub description: Option<String>,
    /// Optional arbitrary structured metadata.
    pub metadata: Option<Value>,
}

/// A runtime registry of [`Feature`] flags.
///
/// Unknown flags resolve to [`FeatureGate::is_enabled`]'s default, which is
/// controlled by the constructor used: [`FeatureGate::new`] /
/// [`FeatureGate::restrictive`] default unknown flags to `false`, while
/// [`FeatureGate::permissive`] defaults them to `true`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FeatureGate {
    features: HashMap<String, Feature>,
    default_enabled: bool,
}

impl FeatureGate {
    /// Creates an empty gate where unknown flags default to disabled.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a gate where unknown (unregistered) flags default to *enabled*.
    pub fn permissive() -> Self {
        Self {
            default_enabled: true,
            ..Default::default()
        }
    }

    /// Creates a gate where unknown (unregistered) flags default to *disabled*.
    ///
    /// This is equivalent to [`FeatureGate::new`] and exists to make intent
    /// explicit at the call site.
    pub fn restrictive() -> Self {
        Self {
            default_enabled: false,
            ..Default::default()
        }
    }

    /// Returns the value used for flags that have not been registered.
    pub fn default_enabled(&self) -> bool {
        self.default_enabled
    }

    /// Enables `name`, registering it if it does not already exist.
    pub fn enable(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.features
            .entry(name.clone())
            .and_modify(|f| f.enabled = true)
            .or_insert(Feature {
                name,
                enabled: true,
                description: None,
                metadata: None,
            });
    }

    /// Disables `name`, registering it if it does not already exist.
    pub fn disable(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.features
            .entry(name.clone())
            .and_modify(|f| f.enabled = false)
            .or_insert(Feature {
                name,
                enabled: false,
                description: None,
                metadata: None,
            });
    }

    /// Sets `name`'s state from a boolean, registering it if needed.
    pub fn set(&mut self, name: impl Into<String>, enabled: bool) {
        if enabled {
            self.enable(name);
        } else {
            self.disable(name);
        }
    }

    /// Attaches (or replaces) a human-readable description for `name`.
    ///
    /// If the feature is not yet registered it is created with the gate's
    /// default enabled state.
    pub fn describe(&mut self, name: impl Into<String>, desc: impl Into<String>) {
        let default_enabled = self.default_enabled;
        let name = name.into();
        let entry = self.features.entry(name.clone()).or_insert(Feature {
            name,
            enabled: default_enabled,
            description: None,
            metadata: None,
        });
        entry.description = Some(desc.into());
    }

    /// Attaches (or replaces) arbitrary structured metadata for `name`.
    ///
    /// If the feature is not yet registered it is created with the gate's
    /// default enabled state.
    pub fn set_metadata(&mut self, name: impl Into<String>, metadata: Value) {
        let default_enabled = self.default_enabled;
        let name = name.into();
        let entry = self.features.entry(name.clone()).or_insert(Feature {
            name,
            enabled: default_enabled,
            description: None,
            metadata: None,
        });
        entry.metadata = Some(metadata);
    }

    /// Returns the description for `name`, if one has been set.
    pub fn description(&self, name: &str) -> Option<&str> {
        self.features
            .get(name)
            .and_then(|f| f.description.as_deref())
    }

    /// Returns the metadata for `name`, if any has been set.
    pub fn metadata(&self, name: &str) -> Option<&Value> {
        self.features.get(name).and_then(|f| f.metadata.as_ref())
    }

    /// Returns the full [`Feature`] record for `name`, if it is registered.
    pub fn get(&self, name: &str) -> Option<&Feature> {
        self.features.get(name)
    }

    /// Returns `true` if `name` is enabled.
    ///
    /// Unregistered flags resolve to the gate's default (see
    /// [`FeatureGate::default_enabled`]).
    pub fn is_enabled(&self, name: &str) -> bool {
        self.features
            .get(name)
            .map(|f| f.enabled)
            .unwrap_or(self.default_enabled)
    }

    /// Returns `true` if `name` has been explicitly registered.
    pub fn is_registered(&self, name: &str) -> bool {
        self.features.contains_key(name)
    }

    /// Flips the state of `name`.
    ///
    /// If `name` is not yet registered it is created and set to the opposite of
    /// the gate's default state. Returns the new state.
    pub fn toggle(&mut self, name: &str) -> bool {
        match self.features.get_mut(name) {
            Some(f) => {
                f.enabled = !f.enabled;
                f.enabled
            }
            None => {
                let new_state = !self.default_enabled;
                self.set(name.to_string(), new_state);
                new_state
            }
        }
    }

    /// Removes `name` from the registry, returning the [`Feature`] if present.
    ///
    /// After removal, `name` resolves to the gate's default state again.
    pub fn remove(&mut self, name: &str) -> Option<Feature> {
        self.features.remove(name)
    }

    /// Removes every registered feature.
    pub fn clear(&mut self) {
        self.features.clear();
    }

    /// Enables every name in `names`, registering any that are unknown.
    pub fn enable_all(&mut self, names: &[&str]) {
        for name in names {
            self.enable(*name);
        }
    }

    /// Disables every name in `names`, registering any that are unknown.
    pub fn disable_all(&mut self, names: &[&str]) {
        for name in names {
            self.disable(*name);
        }
    }

    /// Returns the names of all enabled features, sorted alphabetically.
    pub fn enabled_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .features
            .values()
            .filter(|f| f.enabled)
            .map(|f| f.name.as_str())
            .collect();
        names.sort_unstable();
        names
    }

    /// Returns the names of all disabled features, sorted alphabetically.
    pub fn disabled_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .features
            .values()
            .filter(|f| !f.enabled)
            .map(|f| f.name.as_str())
            .collect();
        names.sort_unstable();
        names
    }

    /// Filters `tools` down to those that are currently enabled, preserving the
    /// input order.
    pub fn filter_enabled<'a>(&self, tools: &[&'a str]) -> Vec<&'a str> {
        tools
            .iter()
            .copied()
            .filter(|t| self.is_enabled(t))
            .collect()
    }

    /// Returns the number of registered features.
    pub fn feature_count(&self) -> usize {
        self.features.len()
    }

    /// Returns `true` if no features have been registered.
    pub fn is_empty(&self) -> bool {
        self.features.is_empty()
    }

    /// Checks a set of required capabilities, returning the names of any that
    /// are not currently enabled. An empty result means all are satisfied.
    pub fn check_required(&self, required: &[&str]) -> Vec<String> {
        required
            .iter()
            .filter(|&&r| !self.is_enabled(r))
            .map(|r| r.to_string())
            .collect()
    }

    /// Returns `true` if every name in `required` is currently enabled.
    pub fn has_all(&self, required: &[&str]) -> bool {
        required.iter().all(|r| self.is_enabled(r))
    }

    /// Reads an environment variable and enables or disables `name` based on its
    /// value.
    ///
    /// The value is interpreted case-insensitively: `1`, `true`, `yes`, and
    /// `on` enable the feature; `0`, `false`, `no`, and `off` disable it. Any
    /// other value (or a missing variable) leaves the gate unchanged and
    /// returns `None`. On success the resolved boolean is returned.
    ///
    /// ```
    /// use agent_feature_gate::FeatureGate;
    ///
    /// std::env::set_var("AGENT_FG_WEB", "true");
    /// let mut gate = FeatureGate::new();
    /// assert_eq!(gate.enable_from_env("web_search", "AGENT_FG_WEB"), Some(true));
    /// assert!(gate.is_enabled("web_search"));
    /// std::env::remove_var("AGENT_FG_WEB");
    /// ```
    pub fn enable_from_env(&mut self, name: impl Into<String>, env_var: &str) -> Option<bool> {
        let raw = std::env::var(env_var).ok()?;
        let enabled = parse_bool(&raw)?;
        self.set(name, enabled);
        Some(enabled)
    }

    /// Serializes the current state to a `serde_json::Value`.
    ///
    /// The output is a JSON object mapping each feature name to its `enabled`
    /// flag, plus optional `description` and `metadata` entries.
    pub fn to_json(&self) -> Value {
        let mut map = serde_json::Map::new();
        for (name, feature) in &self.features {
            let mut obj = serde_json::Map::new();
            obj.insert("enabled".to_string(), Value::Bool(feature.enabled));
            if let Some(desc) = &feature.description {
                obj.insert("description".to_string(), Value::String(desc.clone()));
            }
            if let Some(meta) = &feature.metadata {
                obj.insert("metadata".to_string(), meta.clone());
            }
            map.insert(name.clone(), Value::Object(obj));
        }
        Value::Object(map)
    }
}

/// Parses a permissive boolean from common truthy/falsy string forms.
///
/// Returns `None` for unrecognized values.
fn parse_bool(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn enable_and_check() {
        let mut g = FeatureGate::new();
        g.enable("search");
        assert!(g.is_enabled("search"));
    }

    #[test]
    fn disable_and_check() {
        let mut g = FeatureGate::new();
        g.disable("code");
        assert!(!g.is_enabled("code"));
    }

    #[test]
    fn unknown_flag_default_false() {
        let g = FeatureGate::new();
        assert!(!g.is_enabled("anything"));
        assert!(!g.default_enabled());
    }

    #[test]
    fn permissive_mode_defaults_true() {
        let g = FeatureGate::permissive();
        assert!(g.is_enabled("unknown_flag"));
        assert!(g.default_enabled());
    }

    #[test]
    fn restrictive_mode_defaults_false() {
        let g = FeatureGate::restrictive();
        assert!(!g.is_enabled("unknown_flag"));
    }

    #[test]
    fn set_from_bool() {
        let mut g = FeatureGate::new();
        g.set("x", true);
        assert!(g.is_enabled("x"));
        g.set("x", false);
        assert!(!g.is_enabled("x"));
    }

    #[test]
    fn toggle_flips_state() {
        let mut g = FeatureGate::new();
        g.enable("x");
        assert!(!g.toggle("x"));
        assert!(!g.is_enabled("x"));
    }

    #[test]
    fn toggle_unknown_registers_opposite_of_default() {
        let mut g = FeatureGate::new(); // default false
        assert!(g.toggle("new")); // becomes true
        assert!(g.is_enabled("new"));
        assert!(g.is_registered("new"));
    }

    #[test]
    fn is_registered_distinguishes_default() {
        let g = FeatureGate::permissive();
        // is_enabled is true via default, but it isn't registered.
        assert!(g.is_enabled("ghost"));
        assert!(!g.is_registered("ghost"));
    }

    #[test]
    fn enable_all() {
        let mut g = FeatureGate::new();
        g.enable_all(&["a", "b", "c"]);
        assert!(g.is_enabled("a") && g.is_enabled("b") && g.is_enabled("c"));
    }

    #[test]
    fn disable_all() {
        let mut g = FeatureGate::new();
        g.enable_all(&["a", "b"]);
        g.disable_all(&["a", "b"]);
        assert!(!g.is_enabled("a") && !g.is_enabled("b"));
    }

    #[test]
    fn filter_enabled_preserves_order() {
        let mut g = FeatureGate::new();
        g.enable("search");
        g.disable("code");
        let enabled = g.filter_enabled(&["search", "code", "fetch"]);
        assert_eq!(enabled, vec!["search"]); // fetch unknown, default false
    }

    #[test]
    fn enabled_names_sorted() {
        let mut g = FeatureGate::new();
        g.enable("y");
        g.enable("x");
        g.disable("z");
        assert_eq!(g.enabled_names(), vec!["x", "y"]);
        assert_eq!(g.disabled_names(), vec!["z"]);
    }

    #[test]
    fn check_required_missing() {
        let mut g = FeatureGate::new();
        g.enable("search");
        let missing = g.check_required(&["search", "code"]);
        assert_eq!(missing, vec!["code"]);
    }

    #[test]
    fn check_required_all_present() {
        let mut g = FeatureGate::new();
        g.enable("a");
        g.enable("b");
        assert!(g.check_required(&["a", "b"]).is_empty());
        assert!(g.has_all(&["a", "b"]));
        assert!(!g.has_all(&["a", "b", "c"]));
    }

    #[test]
    fn feature_count_and_empty() {
        let mut g = FeatureGate::new();
        assert!(g.is_empty());
        g.enable("a");
        g.disable("b");
        assert_eq!(g.feature_count(), 2);
        assert!(!g.is_empty());
    }

    #[test]
    fn describe_and_read() {
        let mut g = FeatureGate::new();
        g.describe("web", "web access");
        assert_eq!(g.description("web"), Some("web access"));
        // describing an unknown flag registers it at the default state.
        assert!(!g.is_enabled("web"));
        assert!(g.is_registered("web"));
    }

    #[test]
    fn metadata_round_trip() {
        let mut g = FeatureGate::new();
        g.enable("web");
        g.set_metadata("web", json!({ "rate_limit": 10 }));
        assert_eq!(g.metadata("web").unwrap()["rate_limit"], 10);
        // enabling again must not wipe metadata.
        g.enable("web");
        assert_eq!(g.metadata("web").unwrap()["rate_limit"], 10);
    }

    #[test]
    fn get_returns_full_feature() {
        let mut g = FeatureGate::new();
        g.enable("web");
        g.describe("web", "desc");
        let f = g.get("web").unwrap();
        assert_eq!(f.name, "web");
        assert!(f.enabled);
        assert_eq!(f.description.as_deref(), Some("desc"));
        assert!(g.get("missing").is_none());
    }

    #[test]
    fn remove_reverts_to_default() {
        let mut g = FeatureGate::new();
        g.enable("web");
        assert!(g.is_enabled("web"));
        let removed = g.remove("web").unwrap();
        assert_eq!(removed.name, "web");
        assert!(!g.is_enabled("web")); // back to default
        assert!(g.remove("web").is_none());
    }

    #[test]
    fn clear_empties_registry() {
        let mut g = FeatureGate::new();
        g.enable_all(&["a", "b", "c"]);
        g.clear();
        assert!(g.is_empty());
        assert_eq!(g.feature_count(), 0);
    }

    #[test]
    fn enable_from_env_truthy() {
        let var = "AGENT_FG_TEST_TRUE";
        std::env::set_var(var, "YES");
        let mut g = FeatureGate::new();
        assert_eq!(g.enable_from_env("feat", var), Some(true));
        assert!(g.is_enabled("feat"));
        std::env::remove_var(var);
    }

    #[test]
    fn enable_from_env_falsy() {
        let var = "AGENT_FG_TEST_FALSE";
        std::env::set_var(var, "off");
        let mut g = FeatureGate::new();
        g.enable("feat"); // start enabled
        assert_eq!(g.enable_from_env("feat", var), Some(false));
        assert!(!g.is_enabled("feat"));
        std::env::remove_var(var);
    }

    #[test]
    fn enable_from_env_unset_or_invalid() {
        let var = "AGENT_FG_TEST_MISSING";
        std::env::remove_var(var);
        let mut g = FeatureGate::new();
        assert_eq!(g.enable_from_env("feat", var), None);
        assert!(!g.is_registered("feat"));

        let bad = "AGENT_FG_TEST_BAD";
        std::env::set_var(bad, "maybe");
        assert_eq!(g.enable_from_env("feat", bad), None);
        assert!(!g.is_registered("feat"));
        std::env::remove_var(bad);
    }

    #[test]
    fn parse_bool_forms() {
        for v in ["1", "true", "TRUE", "Yes", " on "] {
            assert_eq!(parse_bool(v), Some(true), "{v:?}");
        }
        for v in ["0", "false", "NO", "Off"] {
            assert_eq!(parse_bool(v), Some(false), "{v:?}");
        }
        assert_eq!(parse_bool("nonsense"), None);
    }

    #[test]
    fn to_json_shape() {
        let mut g = FeatureGate::new();
        g.enable("web");
        g.describe("web", "web access");
        g.set_metadata("web", json!({ "limit": 5 }));
        g.disable("code");

        let value = g.to_json();
        assert_eq!(value["web"]["enabled"], json!(true));
        assert_eq!(value["web"]["description"], json!("web access"));
        assert_eq!(value["web"]["metadata"]["limit"], json!(5));
        assert_eq!(value["code"]["enabled"], json!(false));
        // a feature without description has no such key.
        assert!(value["code"].get("description").is_none());
    }
}
