//! Loading and validating `sources.toml`.

use std::{
    num::NonZeroU64,
    path::{Path, PathBuf},
};

use serde::Deserialize;

const MAX_IN_FLIGHT_LIMIT: u32 = 4;
const DEFAULT_SIZE_CAP_GB: NonZeroU64 = NonZeroU64::new(50).unwrap();

pub fn load(path: &Path) -> Result<Config, ConfigError> {
    todo!("not implemented")
}

pub struct ConfigError {}

#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub data_dir: PathBuf,
    pub secrets_dir: PathBuf,

    /// Stop archiving and alert once the archive reaches this size.
    #[serde(default = "default_size_cap_gb")]
    pub size_cap_gb: NonZeroU64,

    #[serde(default)]
    pub politeness: Politeness,
    pub sources: Vec<Source>,
}

#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Permanent id for a source. Renaming a source orphans its history.
    pub id: String,
    pub kind: SourceKind,

    #[serde(default)]
    pub media: Media,

    /// Name of a file in `secrets_dir` holding the private feed URL.
    pub feed_secret: Option<String>,
    pub sitemap_url: String,
    pub cookies_secret: Option<String>,
    pub schedule: String,

    #[serde(default)]
    pub politeness: PolitenessOverrides,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    Ghost,
    Phrack,
}

/// What to download for a source, in addition to the article text.
#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct Media {
    pub images: bool,
}

impl Default for Media {
    fn default() -> Self {
        Self { images: true }
    }
}

#[derive(Deserialize, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct Politeness {
    /// Seconds between requests to the same host.
    pub delay_secs: u64,

    /// Number of requests allowed in flight at once to the same host.
    pub max_in_flight: MaxInFlight,
}

impl Default for Politeness {
    fn default() -> Self {
        Self {
            delay_secs: 10,
            max_in_flight: MaxInFlight(1),
        }
    }
}

#[derive(Deserialize, Default, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct PolitenessOverrides {
    pub delay_secs: Option<u64>,
    pub max_in_flight: Option<MaxInFlight>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(try_from = "u32")]
pub struct MaxInFlight(u32);

impl TryFrom<u32> for MaxInFlight {
    type Error = String;
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if (1..=MAX_IN_FLIGHT_LIMIT).contains(&value) {
            Ok(Self(value))
        } else {
            Err(format!(
                "must be between 1 and {MAX_IN_FLIGHT_LIMIT}, got {value}"
            ))
        }
    }
}

fn default_size_cap_gb() -> NonZeroU64 {
    DEFAULT_SIZE_CAP_GB
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_zero_size_cap_is_rejected() {
        let toml = r#"
            data_dir = "/data"
            secrets_dir = "/run/secrets"
            size_cap_gb = 0
            sources = []
        "#;

        let err = toml::from_str::<Config>(toml).unwrap_err();

        let msg = err.to_string();
        assert!(
            msg.contains("invalid value: integer `0`, expected a nonzero u64"),
            "{msg}"
        );
    }

    #[test]
    fn unknown_config_key_is_rejected() {
        let toml = r#"
            data_dir = "/data"
            secrets_dir = "/run/secrets"

            [[sources]]
            id = "phrack"
            kind = "phrack"
            sitemap_url = "https://example.com/sitemap.xml"
            schedule = "0 6 * * *"
            my_unknown_field = "my unknown value"
        "#;

        let err = toml::from_str::<Config>(toml).unwrap_err();

        let msg = err.to_string();
        assert!(msg.contains("unknown field `my_unknown_field`"), "{msg}");
    }

    #[test]
    fn minimal_config_gets_defaults() {
        let toml = r#"
            data_dir = "/data"
            secrets_dir = "/run/secrets"

            [[sources]]
            id = "phrack"
            kind = "phrack"
            sitemap_url = "https://example.com/sitemap.xml"
            schedule = "0 6 * * *"
        "#;

        let config: Config = toml::from_str(toml).unwrap();
        let source = &config.sources[0];

        assert_eq!(config.size_cap_gb, DEFAULT_SIZE_CAP_GB);
        assert_eq!(
            config.politeness,
            Politeness {
                delay_secs: 10,
                max_in_flight: MaxInFlight(1)
            }
        );
        assert_eq!(source.media, Media { images: true });
        assert_eq!(
            source.politeness,
            PolitenessOverrides {
                delay_secs: None,
                max_in_flight: None
            }
        );
    }

    #[test]
    fn missing_required_field_is_rejected() {
        let toml = r#"
            data_dir = "/data"
            secrets_dir = "/run/secrets"

            [[sources]]
            kind = "phrack"
            sitemap_url = "https://example.com/sitemap.xml"
            schedule = "0 6 * * *"
        "#;

        let err = toml::from_str::<Config>(toml).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("missing field `id`"), "{msg}");
    }

    #[test]
    fn max_in_flight_above_limit_is_rejected() {
        let too_many = MAX_IN_FLIGHT_LIMIT + 1;
        let toml = format!("max_in_flight = {too_many}");

        let err = toml::from_str::<Politeness>(&toml).unwrap_err();

        let msg = err.to_string();
        assert!(msg.contains(&format!("got {too_many}")), "{msg}");
    }

    #[test]
    fn max_in_flight_zero_is_rejected() {
        let toml = "max_in_flight = 0";

        let err = toml::from_str::<Politeness>(toml).unwrap_err();

        let msg = err.to_string();
        assert!(msg.contains("got 0"), "{msg}");
    }

    #[test]
    fn max_in_flight_at_limit_is_accepted() {
        let toml = format!("max_in_flight = {MAX_IN_FLIGHT_LIMIT}");

        let politeness: Politeness = toml::from_str(&toml).unwrap();

        assert_eq!(politeness.max_in_flight, MaxInFlight(MAX_IN_FLIGHT_LIMIT));
    }
}
