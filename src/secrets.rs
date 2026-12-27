//! Load secrets from files.

use std::{fs, io, path::Path};

use secrecy::{SecretString, zeroize::Zeroizing};

#[derive(Debug, thiserror::Error)]
#[error("can't read secret `{name}`")]
pub struct SecretError {
    name: String,
    source: io::Error,
}

/// Reads the secret in `\<dir>/<name>`, with its trailing newline removed.
pub fn load(dir: &Path, name: &str) -> Result<SecretString, SecretError> {
    let text = fs::read_to_string(dir.join(name)).map_err(|source| SecretError {
        name: name.to_owned(),
        source,
    })?;
    let text = Zeroizing::new(text);

    // Trim trailing newline.
    Ok(SecretString::from(text.trim_end_matches(['\n', '\r'])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::ExposeSecret;
    use tempfile::tempdir;

    #[test]
    fn loaded_secret_has_no_trailing_newline() {
        let text = "https://example.com/feed\n";

        let dir = tempdir().unwrap();
        let file_name = "my-temporary-secret-feed.feed";
        fs::write(dir.path().join(file_name), text).unwrap();

        let secret = load(dir.path(), file_name).unwrap();
        assert_eq!(secret.expose_secret(), "https://example.com/feed");

        dir.close().unwrap();
    }

    #[test]
    fn multiline_secret_keeps_inner_newlines() {
        let text = "first line\nsecond line\n";

        let dir = tempdir().unwrap();
        let file_name = "my-temporary-secret.cookies";
        fs::write(dir.path().join(file_name), text).unwrap();

        let secret = load(dir.path(), file_name).unwrap();
        assert_eq!(secret.expose_secret(), "first line\nsecond line");

        dir.close().unwrap();
    }

    #[test]
    fn missing_secret_error_names_the_secret() {
        let dir = tempdir().unwrap();
        let file_name = "my-temporary-secret-feed.feed";

        let err = load(dir.path(), file_name).unwrap_err();
        assert!(
            matches!(&err, SecretError { name, .. } if name == file_name),
            "{err:?}"
        );

        dir.close().unwrap();
    }
}
