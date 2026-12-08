use derive_more::derive::From;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::types::ChatBoostSource;

/// Unique identifier of the boost
#[derive(
    Default,
    Clone,
    Debug,
    derive_more::Display,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    From
)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
#[from(&'static str, String)]
pub struct BoostId(pub String);

/// This object contains information about a chat boost.
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct ChatBoost {
    /// Unique identifier of the boost.
    pub boost_id: BoostId,

    /// Point in time (Unix timestamp) when the chat was boosted.
    #[serde(with = "crate::types::serde_date_from_unix_timestamp")]
    #[cfg_attr(test, schemars(with = "i64"))]
    pub add_date: Timestamp,

    /// Point in time (Unix timestamp) when the boost will automatically expire,
    /// unless the booster's Telegram Premium subscription is prolonged.
    #[serde(with = "crate::types::serde_date_from_unix_timestamp")]
    #[cfg_attr(test, schemars(with = "i64"))]
    pub expiration_date: Timestamp,

    /// Source of the added boost.
    pub source: ChatBoostSource,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize() {
        let data = r#"
        {
            "boost_id": "4506e1b7e866e33fcbde78fe1746ec3a",
            "add_date": 1721399621,
            "expiration_date": 1745088963,
            "source": {
                "source": "premium",
                "user": {
                    "id": 1459074222,
                    "is_bot": false,
                    "first_name": "shadowchain",
                    "username": "shdwchn10",
                    "language_code": "en",
                    "is_premium": true
                }
            }
        }
        "#;
        serde_json::from_str::<ChatBoost>(data).unwrap();
    }
}
