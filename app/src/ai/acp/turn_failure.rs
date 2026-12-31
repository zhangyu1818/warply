use agent_client_protocol::Error;
use serde_json::Value;

/// ACP's code for a request rejected because the harness lacks valid credentials.
const AUTHENTICATION_REQUIRED: i32 = -32000;
const INTERNAL_ERROR: i32 = -32603;
/// Bounds rendered error text so an agent that attaches a large payload (a backtrace, a whole
/// API response) cannot flood the task status.
pub(super) const MAX_RENDERED_DATA_CHARS: usize = 1000;

/// Anthropic's message for a workspace API usage limit reached during a turn.
const ANTHROPIC_USAGE_LIMIT_PHRASE: &str =
    "You have reached your specified workspace API usage limits";

/// Codex's `data.codexErrorInfo` value for a workspace or account usage limit.
const CODEX_USAGE_LIMIT_EXCEEDED: &str = "usageLimitExceeded";

/// Truncates `text` to [`MAX_RENDERED_DATA_CHARS`] characters, appending `'…'` when shortened.
fn truncate_rendered_data(text: &str) -> String {
    let mut rendered: String = text.chars().take(MAX_RENDERED_DATA_CHARS).collect();
    if rendered.len() < text.len() {
        rendered.push('…');
    }
    rendered
}

/// The message followed by the rendered `data`, if it adds anything.
fn detail(error: &Error) -> String {
    let data = match &error.data {
        None | Some(Value::Null) => return error.message.clone(),
        Some(Value::String(data)) => data.trim().to_owned(),
        Some(data) => data.to_string(),
    };
    if data.is_empty() || data == error.message {
        return error.message.clone();
    }
    let rendered = truncate_rendered_data(&data);
    format!("{}: {rendered}", error.message)
}

/// Classifies a recognized user-actionable ACP turn error into the message shown for it.
/// Returns `None` for unrecognized errors so they stay on the generic error path.
pub(super) fn classify_user_facing_turn_error(agent: &str, error: &Error) -> Option<String> {
    if i32::from(error.code) == AUTHENTICATION_REQUIRED {
        return Some(format_turn_auth_error(agent, error));
    }
    if i32::from(error.code) == INTERNAL_ERROR
        && let Some(message) = format_provider_usage_limit_error(agent, error)
    {
        return Some(message);
    }
    None
}

fn format_turn_auth_error(agent: &str, error: &Error) -> String {
    let detail = detail(error);
    let detail = detail.trim();
    if detail.is_empty() {
        format!(
            "Agent '{agent}' authentication failed. Check or refresh the credentials or API key configured for this agent."
        )
    } else {
        let separator = sentence_separator(detail);
        format!(
            "Agent '{agent}' authentication failed: {detail}{separator}Check or refresh the credentials or API key configured for this agent."
        )
    }
}

fn format_provider_usage_limit_error(agent: &str, error: &Error) -> Option<String> {
    if let Some(detail) = extract_anthropic_usage_limit_detail(error) {
        let separator = sentence_separator(&detail);
        return Some(format!(
            "Provider API usage limit reached for agent '{agent}': {detail}{separator}Check your provider workspace billing and usage limits."
        ));
    }
    let is_codex_usage_limit = error
        .data
        .as_ref()
        .and_then(|data| data.get("codexErrorInfo"))
        .and_then(Value::as_str)
        == Some(CODEX_USAGE_LIMIT_EXCEEDED);
    if is_codex_usage_limit {
        return Some(format!(
            "Provider API usage limit reached for agent '{agent}'. Check your provider workspace billing and usage limits."
        ));
    }
    None
}

fn extract_anthropic_usage_limit_detail(error: &Error) -> Option<String> {
    let raw = if let Some(idx) = error.message.find(ANTHROPIC_USAGE_LIMIT_PHRASE) {
        error.message[idx..].trim()
    } else {
        let data_str = error.data.as_ref()?.as_str()?;
        let idx = data_str.find(ANTHROPIC_USAGE_LIMIT_PHRASE)?;
        data_str[idx..].trim()
    };
    Some(truncate_rendered_data(raw))
}

fn sentence_separator(text: &str) -> &'static str {
    match text.chars().last() {
        Some('.' | '!' | '?') => " ",
        _ => ". ",
    }
}
