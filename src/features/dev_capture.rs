//! The hooks of the local super-admin tool. Without the `dev-admin` feature they do nothing and cost
//! nothing; with it (and only where it was enabled) they feed the local database. Callers never
//! learn whether anything was recorded.

use serde_json::Value;

/// An error worth remembering: what kind it is, where it came from and what it said.
#[allow(unused_variables)]
pub fn error(kind: &str, source: &str, message: &str, detail: &str, context: &Value) {
    #[cfg(feature = "dev-admin")]
    crate::features::dev_admin::capture(kind, source, message, detail, context);
}

/// What a turn spent: (input, output, cost) for this agent, model and effort.
#[allow(unused_variables)]
pub fn spend(
    project: &str,
    agent: &str,
    model: &str,
    effort: &str,
    usage: (i64, i64, Option<f64>),
) {
    #[cfg(feature = "dev-admin")]
    crate::features::dev_admin::capture_spend(&crate::features::dev_admin::SpendEntry {
        project,
        agent,
        model,
        effort,
        input: usage.0,
        output: usage.1,
        cost: usage.2,
    });
}

/// Whether this is the super-admin PC (always false without the `dev-admin` feature).
pub fn super_admin() -> bool {
    #[cfg(feature = "dev-admin")]
    {
        crate::features::dev_admin::is_super_admin()
    }
    #[cfg(not(feature = "dev-admin"))]
    {
        false
    }
}

/// The app id of the Studio window: it is how the desktop finds the right icon and launcher.
pub fn app_id() -> &'static str {
    if super_admin() {
        "chxstudio-admin"
    } else {
        "chxstudio"
    }
}
