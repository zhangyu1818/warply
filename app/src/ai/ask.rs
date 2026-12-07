use std::{collections::HashSet, sync::Arc};

use warp_core::command::ExitCode;
use warp_terminal::model::BlockIndex;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskAIType {
    FromTextSelection {
        text: Arc<String>,
        populate_input_box: bool,
    },
    FromBlock {
        input: Arc<String>,
        output: Arc<String>,
        exit_code: ExitCode,
        block_index: BlockIndex,
    },
    FromBlocks {
        block_indices: HashSet<BlockIndex>,
    },
    FromAICommandSearch {
        query: Arc<String>,
    },
}
