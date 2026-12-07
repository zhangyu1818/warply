use serde::Serialize;

use ai::llm_id::LLMId;

use {super::AIAgentExchangeId, ai_types::AIConversationId};

#[derive(Clone, Default, Debug, Serialize)]
pub struct AIIdentifiers {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_conversation_id: Option<AIConversationId>,
    #[serde(rename = "exchange_id", skip_serializing_if = "Option::is_none")]
    pub client_exchange_id: Option<AIAgentExchangeId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_id: Option<LLMId>,
}
