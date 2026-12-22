use mime::Mime;
use serde::{Deserialize, Serialize};

use crate::types::{FileMeta, Seconds};

/// This object represents a voice note.
///
/// [The official docs](https://core.telegram.org/bots/api#voice).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Voice {
    /// Metadata of the voice file.
    #[serde(flatten)]
    pub file: FileMeta,

    /// Duration of the audio in seconds as defined by sender.
    pub duration: Seconds,

    /// MIME type of the file as defined by sender.
    #[serde(default, with = "crate::types::non_telegram_types::mime::opt_deser")]
    #[cfg_attr(test, schemars(with = "Option<String>"))]
    pub mime_type: Option<Mime>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_without_mime_type() {
        let json = r#"{
            "file_id":"id",
            "file_unique_id":"",
            "duration":3
        }"#;
        let actual = serde_json::from_str::<Voice>(json).unwrap();
        assert_eq!(actual.mime_type, None);
        assert_eq!(actual.duration, Seconds::from_seconds(3));
    }

    #[test]
    fn deserialize_null_mime_type() {
        let json = r#"{
            "file_id":"id",
            "file_unique_id":"",
            "duration":3,
            "mime_type":null
        }"#;
        let actual = serde_json::from_str::<Voice>(json).unwrap();
        assert_eq!(actual.mime_type, None);
        assert_eq!(actual.duration, Seconds::from_seconds(3));
    }

    #[test]
    fn serde_round_trip() {
        for mime_type in [None, Some("audio/ogg".parse().unwrap())] {
            let voice = Voice {
                file: FileMeta { id: "id".into(), unique_id: "unique_id".into(), size: 1234 },
                duration: Seconds::from_seconds(3),
                mime_type,
            };
            let json = serde_json::to_string(&voice).unwrap();
            assert_eq!(serde_json::from_str::<Voice>(&json).unwrap(), voice);
        }
    }
}
