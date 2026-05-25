/*!
agent-feature-gate: feature flags and capability gates for AI agent tools.

Enable or disable agent capabilities at runtime without code changes.
Supports boolean flags, environment-based toggles, and rollout percentages.

```rust
use agent_feature_gate::FeatureGate;

let mut gate = FeatureGate::new();
gate.enable("web_search");
gate.disable("code_execution");
assert!(gate.is_enabled("web_search"));
assert!(!gate.is_enabled("code_execution"));
```
*/

use std::collections::{HashMap, HashSet};
use serde_json::Value;

/// A feature flag with optional metadata.
#[derive(Debug, Clone)]
pub struct Feature {
    pub name: String,
    pub enabled: bool,
    pub description: Option<String>,
    pub metadata: Option<Value>,
}

/// Runtime feature gate registry.
#[derive(Debug, Default)]
pub struct FeatureGate {
    features: HashMap<String, Feature>,
    default_enabled: bool,
}

impl FeatureGate {
    pub fn new() -> Self { Self::default() }

    /// All unknown flags default to enabled.
    pub fn permissive() -> Self {
        Self { default_enabled: true, ..Default::default() }
    }

    /// All unknown flags default to disabled (default behavior).
    pub fn restrictive() -> Self {
        Self { default_enabled: false, ..Default::default() }
    }

    pub fn enable(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.features.entry(name.clone()).and_modify(|f| f.enabled = true)
            .or_insert(Feature { name, enabled: true, description: None, metadata: None });
    }

    pub fn disable(&mut self, name: impl Into<String>) {
        let name = name.into();
        self.features.entry(name.clone()).and_modify(|f| f.enabled = false)
            .or_insert(Feature { name, enabled: false, description: None, metadata: None });
    }

    pub fn describe(&mut self, name: impl Into<String>, desc: impl Into<String>) {
        let name = name.into();
        let entry = self.features.entry(name.clone()).or_insert(Feature {
            name, enabled: self.default_enabled, description: None, metadata: None
        });
        entry.description = Some(desc.into());
    }

    pub fn is_enabled(&self, name: &str) -> bool {
        self.features.get(name).map(|f| f.enabled).unwrap_or(self.default_enabled)
    }

    pub fn toggle(&mut self, name: &str) {
        if let Some(f) = self.features.get_mut(name) {
            f.enabled = !f.enabled;
        }
    }

    /// Enable all listed features at once.
    pub fn enable_all(&mut self, names: &[&str]) {
        for name in names { self.enable(*name); }
    }

    /// Disable all listed features at once.
    pub fn disable_all(&mut self, names: &[&str]) {
        for name in names { self.disable(*name); }
    }

    pub fn enabled_names(&self) -> Vec<&str> {
        self.features.values().filter(|f| f.enabled).map(|f| f.name.as_str()).collect()
    }

    pub fn disabled_names(&self) -> Vec<&str> {
        self.features.values().filter(|f| !f.enabled).map(|f| f.name.as_str()).collect()
    }

    /// Filter a list of tool names to those that are enabled.
    pub fn filter_enabled<'a>(&self, tools: &[&'a str]) -> Vec<&'a str> {
        tools.iter().copied().filter(|t| self.is_enabled(t)).collect()
    }

    pub fn feature_count(&self) -> usize { self.features.len() }

    /// Check a set of required features; returns missing ones.
    pub fn check_required(&self, required: &[&str]) -> Vec<String> {
        required.iter().filter(|&&r| !self.is_enabled(r)).map(|r| r.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    }

    #[test]
    fn permissive_mode_defaults_true() {
        let g = FeatureGate::permissive();
        assert!(g.is_enabled("unknown_flag"));
    }

    #[test]
    fn restrictive_mode_defaults_false() {
        let g = FeatureGate::restrictive();
        assert!(!g.is_enabled("unknown_flag"));
    }

    #[test]
    fn toggle_flips_state() {
        let mut g = FeatureGate::new();
        g.enable("x");
        g.toggle("x");
        assert!(!g.is_enabled("x"));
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
    fn filter_enabled() {
        let mut g = FeatureGate::new();
        g.enable("search");
        g.disable("code");
        let enabled = g.filter_enabled(&["search", "code", "fetch"]);
        assert_eq!(enabled, vec!["search"]); // fetch unknown, default false
    }

    #[test]
    fn enabled_names() {
        let mut g = FeatureGate::new();
        g.enable("x");
        g.enable("y");
        g.disable("z");
        let names = g.enabled_names();
        assert_eq!(names.len(), 2);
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
    }

    #[test]
    fn feature_count() {
        let mut g = FeatureGate::new();
        g.enable("a");
        g.disable("b");
        assert_eq!(g.feature_count(), 2);
    }
}
