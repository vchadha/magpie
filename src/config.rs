use serde::Deserialize;

/// What to download for a source, on top of the article text.
#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct Media {
    pub images: bool, // default to true
}

impl Default for Media {
    fn default() -> Self {
        Self { images: true }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_media_table_uses_defaults() {
        let media: Media = toml::from_str("").unwrap();
        assert_eq!(media, Media { images: true })
    }

    #[test]
    fn misspelt_key_is_rejected_not_ignored() {
        let err = toml::from_str::<Media>("img = true").unwrap_err();
        assert!(err.to_string().contains("unknown field `img`"), "{err}")
    }
}
