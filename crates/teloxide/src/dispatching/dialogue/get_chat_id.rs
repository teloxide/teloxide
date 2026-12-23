use crate::types::{
    BusinessConnection, CallbackQuery, Chat, ChatId, ChatJoinRequest, ChatMemberUpdated, Message,
    Update, UpdateKind,
};

/// Something that may have a chat ID.
pub trait GetChatId {
    #[must_use]
    fn chat_id(&self) -> Option<ChatId>;
}

impl GetChatId for Message {
    fn chat_id(&self) -> Option<ChatId> {
        Some(self.chat.id)
    }
}

impl GetChatId for CallbackQuery {
    fn chat_id(&self) -> Option<ChatId> {
        self.message.as_ref().map(|mes| mes.chat().id)
    }
}

impl GetChatId for Update {
    fn chat_id(&self) -> Option<ChatId> {
        match &self.kind {
            // There is no `Chat` in this update, only its ID.
            UpdateKind::BusinessConnection(connection) => connection.chat_id(),
            _ => self.chat().map(|chat| chat.id),
        }
    }
}

impl GetChatId for BusinessConnection {
    fn chat_id(&self) -> Option<ChatId> {
        Some(self.user_chat_id.into())
    }
}

impl GetChatId for Chat {
    fn chat_id(&self) -> Option<ChatId> {
        Some(self.id)
    }
}

impl GetChatId for ChatMemberUpdated {
    fn chat_id(&self) -> Option<ChatId> {
        Some(self.chat.id)
    }
}

impl GetChatId for ChatJoinRequest {
    fn chat_id(&self) -> Option<ChatId> {
        Some(self.chat.id)
    }
}

#[cfg(test)]
mod tests {
    use dptree::deps;

    use crate::{
        dispatching::{
            dialogue::{self, InMemStorage},
            distribution::default_distribution_function,
            UpdateFilterExt,
        },
        types::UserId,
    };

    use super::*;

    const BUSINESS_CONNECTION: &str = r#"{
        "update_id": 1,
        "business_connection": {
            "id": "abcdef",
            "user": {"id": 42, "is_bot": false, "first_name": "First"},
            "user_chat_id": 43,
            "date": 1734242378,
            "is_enabled": true
        }
    }"#;

    const MESSAGE: &str = r#"{
        "update_id": 2,
        "message": {
            "message_id": 1,
            "date": 1734242378,
            "chat": {"id": 43, "type": "private", "first_name": "First"},
            "text": "hello"
        }
    }"#;

    const INLINE_QUERY: &str = r#"{
        "update_id": 3,
        "inline_query": {
            "id": "1",
            "from": {"id": 42, "is_bot": false, "first_name": "First"},
            "query": "",
            "offset": ""
        }
    }"#;

    fn update(json: &str) -> Update {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn update_chat_id() {
        assert_eq!(update(BUSINESS_CONNECTION).chat_id(), Some(UserId(43).into()));
        assert_eq!(update(MESSAGE).chat_id(), Some(ChatId(43)));
        assert_eq!(update(INLINE_QUERY).chat_id(), None);
    }

    #[test]
    fn business_connection_is_ordered_with_its_chat() {
        let key = default_distribution_function(&update(BUSINESS_CONNECTION));
        assert!(key.is_some());
        assert_eq!(key, default_distribution_function(&update(MESSAGE)));
    }

    // Regression test for <https://github.com/teloxide/teloxide/issues/1234>.
    #[tokio::test]
    async fn business_connection_enters_dialogue() {
        let handler = dialogue::enter::<Update, InMemStorage<()>, (), _>()
            .branch(Update::filter_business_connection().endpoint(|| async {}));

        let result =
            handler.dispatch(deps![update(BUSINESS_CONNECTION), InMemStorage::<()>::new()]).await;
        assert!(result.is_break());
    }
}
