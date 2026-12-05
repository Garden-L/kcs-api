use std::ffi::OsString;
use std::path::Path;

use crate::Error;

pub(crate) const SERVICE_KEY_VAR: &str = "PUBLIC_DATA_SERVICE_KEY";

pub(crate) fn resolve_from_environment_or_file(
    environment_key: Option<OsString>,
    path: &Path,
) -> Result<String, Error> {
    if let Some(key) = environment_key {
        let key = key
            .into_string()
            .map_err(|_| Error::Invalid("PUBLIC_DATA_SERVICE_KEY must be valid UTF-8".into()))?;
        return validate_key(key);
    }
    read_key_from_file(path)
}

pub(crate) fn read_key_from_file(path: &Path) -> Result<String, Error> {
    let entries = dotenvy::from_path_iter(path).map_err(|error| {
        if error.not_found() {
            Error::Invalid("PUBLIC_DATA_SERVICE_KEY is not set and .env file was not found".into())
        } else {
            Error::Invalid("could not read .env file".into())
        }
    })?;
    let mut key = None;
    for entry in entries {
        let (name, value) =
            entry.map_err(|_| Error::Invalid("could not parse .env file".into()))?;
        if name == SERVICE_KEY_VAR && key.is_none() {
            key = Some(value);
        }
    }
    validate_key(key.ok_or_else(|| {
        Error::Invalid("PUBLIC_DATA_SERVICE_KEY is missing from .env file".into())
    })?)
}

fn validate_key(key: String) -> Result<String, Error> {
    if key.trim().is_empty() {
        return Err(Error::Invalid("PUBLIC_DATA_SERVICE_KEY is empty".into()));
    }
    Ok(key)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn environment_takes_precedence_over_dotenv() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(".env");
        fs::write(&path, "PUBLIC_DATA_SERVICE_KEY=file-key\n").unwrap();

        assert_eq!(
            resolve_from_environment_or_file(Some(OsString::from("environment-key")), &path)
                .unwrap(),
            "environment-key"
        );
    }

    #[test]
    fn empty_environment_key_does_not_silently_fall_back_to_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(".env");
        fs::write(&path, "PUBLIC_DATA_SERVICE_KEY=file-key\n").unwrap();

        assert!(resolve_from_environment_or_file(Some(OsString::from("")), &path).is_err());
    }

    #[test]
    fn dotenv_supports_quoted_keys_without_changing_process_environment() {
        let original_environment = std::env::var_os(SERVICE_KEY_VAR);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(".env");
        fs::write(
            &path,
            "# local config\nPUBLIC_DATA_SERVICE_KEY='file+/=key'\n",
        )
        .unwrap();

        assert_eq!(
            resolve_from_environment_or_file(None, &path).unwrap(),
            "file+/=key"
        );
        assert_eq!(std::env::var_os(SERVICE_KEY_VAR), original_environment);
    }

    #[test]
    fn missing_and_malformed_config_fail_without_exposing_key_content() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(".env");
        assert!(resolve_from_environment_or_file(None, &path).is_err());

        fs::write(&path, "PUBLIC_DATA_SERVICE_KEY='private-secret\n").unwrap();
        let message = resolve_from_environment_or_file(None, &path)
            .unwrap_err()
            .to_string();
        assert!(!message.contains("private-secret"));
    }
}
