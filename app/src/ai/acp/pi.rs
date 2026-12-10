use agent_client_protocol::schema::Meta;
use serde_json::Value;

pub(super) const AGENT_ID: &str = "pi-acp";

/// The startup notice pi-acp attaches to `session/new`, when it has one. pi-acp also streams
/// the same text as the session's first agent message chunk, ahead of any prompt, so callers
/// can recognize and drop that chunk. With `quietStartup` set this is only ever the "new Pi
/// version available" notice, which pi-acp produces by querying the npm registry on every new
/// session and offers no way to turn off.
pub(super) fn startup_message(session_meta: Option<&Meta>) -> Option<String> {
    session_meta
        .and_then(|meta| meta.get("piAcp"))
        .and_then(|pi_acp| pi_acp.get("startupInfo"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// Whether an agent message chunk is a Pi extension's UI notification rather than model output.
/// pi-acp has no other channel for `ctx.ui.notify` calls, such as pi-mcp-adapter's connection
/// status lines, so it streams them as agent message chunks tagged with `_meta.piAcp.notify`.
pub(super) fn is_notification(chunk_meta: Option<&Meta>) -> bool {
    chunk_meta
        .and_then(|meta| meta.get("piAcp"))
        .and_then(|pi_acp| pi_acp.get("notify"))
        .is_some()
}
