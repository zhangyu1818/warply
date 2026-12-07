mod helper;
mod model_impl;

use chrono::{DateTime, Local};
pub use helper::AIBlockModelHelper;
pub use model_impl::*;

use warpui::{AppContext, ViewContext};
use {
    crate::ai::agent::AIAgentExchangeId, crate::ai::agent::AIAgentInput,
    crate::ai::agent::AIAgentOutput, crate::ai::agent::CancellationReason,
    crate::ai::agent::RenderableAIError, crate::ai::agent::Shared, ai::llm_id::LLMId,
    ai_types::AIConversationId,
};
#[derive(Debug, Clone, Copy)]
pub enum PassiveRequestType {
    CodeDiff,
}

/// The type of request that triggered the AI block.
#[derive(Default, Debug, Clone, Copy)]
pub enum AIRequestType {
    #[default]
    Active,
    Passive(PassiveRequestType),
}

impl AIRequestType {
    pub fn is_active(&self) -> bool {
        matches!(self, AIRequestType::Active)
    }

    pub fn is_passive(&self) -> bool {
        matches!(self, AIRequestType::Passive(_))
    }

    pub fn is_passive_code_diff(&self) -> bool {
        matches!(self, AIRequestType::Passive(PassiveRequestType::CodeDiff))
    }
}

/// UI-layer representation of agent output to be rendered in an [`AIBlock`].
#[derive(Debug, Clone)]
pub enum AIBlockOutputStatus {
    Pending,
    PartiallyReceived {
        output: Shared<AIAgentOutput>,
    },
    Complete {
        output: Shared<AIAgentOutput>,
    },
    Cancelled {
        partial_output: Option<Shared<AIAgentOutput>>,
        reason: CancellationReason,
    },
    Failed {
        partial_output: Option<Shared<AIAgentOutput>>,
        error: RenderableAIError,
    },
}

impl AIBlockOutputStatus {
    /// Returns true if the response is still actively being streamed from the agent.
    pub fn is_streaming(&self) -> bool {
        matches!(
            self,
            AIBlockOutputStatus::Pending | AIBlockOutputStatus::PartiallyReceived { .. }
        )
    }

    /// Returns `true` if the response stream was cancelled.
    pub fn is_cancelled(&self) -> bool {
        matches!(self, AIBlockOutputStatus::Cancelled { .. })
    }

    /// Returns the reason for the cancellation, if any.
    pub fn cancellation_reason(&self) -> Option<&CancellationReason> {
        match self {
            AIBlockOutputStatus::Cancelled { reason, .. } => Some(reason),
            _ => None,
        }
    }

    pub fn is_complete(&self) -> bool {
        matches!(self, AIBlockOutputStatus::Complete { .. })
    }

    /// Returns the output to be rendered, if any.
    pub fn output_to_render(&self) -> Option<Shared<AIAgentOutput>> {
        match self {
            AIBlockOutputStatus::Pending => None,
            AIBlockOutputStatus::PartiallyReceived { output } => Some(output.get_owned()),
            AIBlockOutputStatus::Complete { output } => Some(output.get_owned()),
            AIBlockOutputStatus::Cancelled { partial_output, .. } => {
                partial_output.as_ref().map(Shared::get_owned)
            }
            AIBlockOutputStatus::Failed { partial_output, .. } => {
                partial_output.as_ref().map(Shared::get_owned)
            }
        }
    }

    pub fn error(&self) -> Option<&RenderableAIError> {
        match self {
            AIBlockOutputStatus::Failed { error, .. } => Some(error),
            _ => None,
        }
    }
}

/// Function signature for a callback that may be supplied to
/// [`AIBlockModel::subscribe_to_updates`], to be called whenever a new event is received from the
/// agent.
pub type OutputStatusUpdateCallback<V> = Box<dyn FnMut(&mut V, &mut ViewContext<V>)>;

/// Trait to be implemented by data structures that provide the necessary data to back an
/// [`AIBlock`] view.
///
/// You might wonder why this is a trait, as opposed to just a single struct. It's actually quite
/// convenient to have an abstraction layer to completely decouple the model layer for a live agent
/// response stream from data for a restored AI block from history, or an imported AI block for
/// debugging.
pub trait AIBlockModel {
    type View;

    /// Returns the status of the agent output to be rendered in the AI block.
    fn status(&self, app: &AppContext) -> AIBlockOutputStatus;

    /// Returns the model ID used to generate the output in this block, which may differ from the
    /// requested model ID because of failover, etc.
    fn model_id(&self, app: &AppContext) -> Option<LLMId>;

    /// Return `true` if the block is a restored-from-history AI block.
    fn is_restored(&self) -> bool {
        false
    }

    /// Return `true` if the block was created in the process of forking a conversation.
    fn is_forked(&self) -> bool {
        false
    }

    fn query_sent_at(&self, _app: &AppContext) -> Option<DateTime<Local>> {
        None
    }

    /// Returns the [`LLMId`] for the base model used to generate output in this block.
    fn base_model<'a>(&'a self, app: &'a AppContext) -> Option<&'a LLMId>;

    /// Returns the [`AIAgentInput`]s corresponding to the user input to the Agent to be rendered
    /// in this block.
    fn inputs_to_render<'a>(&'a self, app: &'a AppContext) -> &'a [AIAgentInput];

    /// Returns the conversation ID for this block.
    fn conversation_id(&self, app: &AppContext) -> Option<AIConversationId>;

    /// Returns the exchange ID for this block.
    fn exchange_id(&self, _app: &AppContext) -> Option<AIAgentExchangeId> {
        None
    }

    /// Registers the provided `callback` to be called each time an update is received in the agent
    /// response stream.
    fn on_updated_output(
        &self,
        callback: OutputStatusUpdateCallback<Self::View>,
        ctx: &mut ViewContext<Self::View>,
    );

    /// Returns the type of request that triggered the AI block.
    fn request_type(&self, app: &AppContext) -> AIRequestType;
}

#[cfg(any(test, feature = "integration_tests"))]
pub mod testing {
    use warpui::{AppContext, ViewContext};

    use {
        crate::ai::agent::AIAgentInput, crate::ai::agent::AIAgentOutput, crate::ai::agent::Shared,
        crate::ai::blocklist::AIBlock, crate::ai::blocklist::model::AIRequestType,
        crate::ai::blocklist::model::PassiveRequestType, ai::llm_id::LLMId,
        ai_types::AIConversationId,
    };

    use super::{AIBlockModel, AIBlockOutputStatus, OutputStatusUpdateCallback};

    pub struct FakeAIBlockModel {
        input: Vec<AIAgentInput>,
        /// `None` models a block that is still streaming output, so its status
        /// stays [`AIBlockOutputStatus::Pending`].
        output: Option<Shared<AIAgentOutput>>,
        model_id: LLMId,
    }

    impl FakeAIBlockModel {
        pub fn new(input: Vec<AIAgentInput>, output: AIAgentOutput) -> Self {
            Self {
                input,
                output: Some(Shared::new(output)),
                model_id: "fake-llm".to_owned().into(),
            }
        }

        /// Builds a fake model whose status stays [`AIBlockOutputStatus::Pending`],
        /// modeling a block that is still streaming output.
        pub fn new_streaming(input: Vec<AIAgentInput>) -> Self {
            Self {
                input,
                output: None,
                model_id: "fake-llm".to_owned().into(),
            }
        }
    }

    impl AIBlockModel for FakeAIBlockModel {
        type View = AIBlock;

        fn status(&self, _app: &AppContext) -> AIBlockOutputStatus {
            match &self.output {
                Some(output) => AIBlockOutputStatus::Complete {
                    output: output.clone(),
                },
                None => AIBlockOutputStatus::Pending,
            }
        }

        fn model_id(&self, _app: &AppContext) -> Option<LLMId> {
            None
        }

        fn base_model<'a>(&'a self, _app: &'a AppContext) -> Option<&'a LLMId> {
            Some(&self.model_id)
        }

        fn inputs_to_render<'a>(&'a self, _app: &'a AppContext) -> &'a [AIAgentInput] {
            &self.input
        }

        fn conversation_id(&self, _app: &AppContext) -> Option<AIConversationId> {
            None
        }

        fn on_updated_output(
            &self,
            _callback: OutputStatusUpdateCallback<AIBlock>,
            _ctx: &mut ViewContext<AIBlock>,
        ) {
        }

        fn request_type(&self, app: &AppContext) -> AIRequestType {
            if self
                .inputs_to_render(app)
                .iter()
                .any(|input| input.auto_code_diff_query().is_some())
            {
                AIRequestType::Passive(PassiveRequestType::CodeDiff)
            } else {
                AIRequestType::Active
            }
        }
    }
}
