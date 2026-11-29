//! The opt-in for tooling that opens the real `rs09-client` window.
//!
//! Tests and agents are headless by default (the test-world kit, `live_world`,
//! the headless agent). An automation entry point that starts the visual
//! client calls [`require`] first: it refuses unless `RS09_ALLOW_VISUAL=1` is
//! set, so a background session never puts a window on a developer's desktop
//! by accident. Running `rs09-client` by hand or `tools/play.ps1` is not gated.

/// The variable that allows a visual client run.
pub const VARIABLE: &str = "RS09_ALLOW_VISUAL";

/// Refuses, naming the variable to set, unless `RS09_ALLOW_VISUAL=1` is set.
/// `what` names the entry point in the message.
#[allow(dead_code)] // called by client-smoke (CodeWithBryan/rustscape#70)
pub fn require(what: &str) -> Result<(), String> {
    check(
        std::env::var_os(VARIABLE).is_some_and(|value| value == "1"),
        what,
    )
}

fn check(allowed: bool, what: &str) -> Result<(), String> {
    if allowed {
        return Ok(());
    }
    Err(format!(
        "{what} opens the visual rs09-client window, so it does not run by default: \
         tests and agents are headless (the test-world kit, live_world, the headless agent). \
         Set {VARIABLE}=1 to run it when a check needs real rendering or click picking \
         (the client is started muted and closed afterwards)."
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn refuses_unless_allowed() {
        let refused = super::check(false, "client-smoke").unwrap_err();
        assert!(refused.starts_with("client-smoke opens"));
        assert!(refused.contains("RS09_ALLOW_VISUAL=1"));
        assert!(super::check(true, "client-smoke").is_ok());
    }
}
