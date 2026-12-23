use teloxide_core::types::{ChatId, Update};

use crate::dispatching::dialogue::GetChatId;

/// Default distribution key for dispatching.
#[derive(Debug, Hash, PartialEq, Eq, Clone)]
pub struct DefaultKey(ChatId);

pub(crate) fn default_distribution_function(update: &Update) -> Option<DefaultKey> {
    update.chat_id().map(DefaultKey)
}
