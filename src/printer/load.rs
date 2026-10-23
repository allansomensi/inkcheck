use crate::error::{AppError, ErrorKind};
use include_dir::{Dir, include_dir};
use serde_json::Value;
use std::{fs, path::Path};

/// A static directory containing printer json files.
static INTERNAL_DATA_DIR: Dir = include_dir!("assets/data");

/// Returns `true` if `path` is a `.json` file whose stem matches `brand` (case-insensitive).
fn is_brand_file(path: &Path, brand_lower: &str) -> bool {
    path.extension().and_then(|ext| ext.to_str()) == Some("json")
        && path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.to_lowercase() == brand_lower)
}

/// Parses a brand file and extracts the entry for `model`, if present.
fn find_model(json_str: &str, model: &str, source: &Path) -> Result<Option<Value>, AppError> {
    let json: Value = serde_json::from_str(json_str).map_err(|e| {
        AppError::new(ErrorKind::Parse(format!(
            "invalid printer data file '{}': {e}",
            source.display()
        )))
    })?;

    Ok(json.get(model).cloned())
}

/// Looks up `model` in the brand file of a user-provided data directory.
fn load_from_custom_dir(
    dir: &Path,
    brand_lower: &str,
    model: &str,
) -> Result<Option<Value>, AppError> {
    if !dir.is_dir() {
        return Err(AppError::new(ErrorKind::InvalidDirectory));
    }

    let brand_file = fs::read_dir(dir)
        .map_err(|_| AppError::new(ErrorKind::DirectoryRead))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| is_brand_file(path, brand_lower));

    match brand_file {
        Some(path) => {
            let json_str = fs::read_to_string(&path)?;
            find_model(&json_str, model, &path)
        }
        None => Ok(None),
    }
}

/// Looks up `model` in the brand file bundled with the binary.
fn load_from_internal_data(brand_lower: &str, model: &str) -> Result<Option<Value>, AppError> {
    match INTERNAL_DATA_DIR
        .files()
        .find(|file| is_brand_file(file.path(), brand_lower))
    {
        Some(file) => match file.contents_utf8() {
            Some(json_str) => find_model(json_str, model, file.path()),
            None => Ok(None),
        },
        None => Ok(None),
    }
}

/// Loads printer data from a JSON file based on the brand and model.
///
/// When `data_dir` is provided, the brand file in that directory is searched first. If it
/// does not exist or does not describe the model, the data bundled in [`INTERNAL_DATA_DIR`]
/// is used as a fallback, so custom directories only need to contain additions.
pub fn load_printer(brand: &str, model: &str, data_dir: Option<&Path>) -> Result<Value, AppError> {
    let brand_lower = brand.to_lowercase();

    if let Some(dir) = data_dir
        && let Some(value) = load_from_custom_dir(dir, &brand_lower, model)?
    {
        return Ok(value);
    }

    load_from_internal_data(&brand_lower, model)?
        .ok_or_else(|| AppError::new(ErrorKind::UnsupportedPrinter(model.to_string())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_bundled_model() {
        let value =
            load_printer("Xerox", "Xerox AltaLink C8030 Multifunction Printer", None).unwrap();
        assert!(value.get("toner").is_some());
    }

    #[test]
    fn unknown_model_is_unsupported() {
        assert!(load_printer("Xerox", "Xerox Unknown Model", None).is_err());
        assert!(load_printer("NoSuchBrand", "NoSuchBrand X", None).is_err());
    }

    #[test]
    fn bundled_data_files_are_valid_json() {
        for file in INTERNAL_DATA_DIR.files() {
            let json_str = file.contents_utf8().expect("data file is UTF-8");
            assert!(
                serde_json::from_str::<Value>(json_str).is_ok(),
                "invalid JSON in {}",
                file.path().display()
            );
        }
    }

    #[test]
    fn custom_dir_falls_back_to_bundled_data() {
        let dir = std::env::temp_dir().join(format!("inkcheck-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("acme.json"), r#"{ "ACME P1": { "toner": {} } }"#).unwrap();

        let custom = load_printer("ACME", "ACME P1", Some(&dir));
        let bundled = load_printer(
            "Xerox",
            "Xerox AltaLink C8030 Multifunction Printer",
            Some(&dir),
        );
        let _ = fs::remove_dir_all(&dir);

        assert!(custom.is_ok());
        assert!(bundled.is_ok());
    }
}
