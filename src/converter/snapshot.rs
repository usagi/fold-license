//! Deserializes pre-existing license snapshots (`.toml`, `.json`, `.msgpack`) for multi-stage CI folding.

use std::{fs, path::Path};

use extrude_licenses::{decode_text_bytes, parse_licenses_bytes};

use crate::{
	conf::Format,
	error::FoldError,
	license_type::{LicenseData, LicenseDatum, LicenseDocument},
};

/// Loads a [`LicenseData`] snapshot from `bytes` using an optional [`Format`] hint.
///
/// When `format_hint` is `None`, auto-detects JSON (including UTF-8/UTF-16 BOM, `cargo-license`,
/// `license-checker`, and `pnpm` schemas), TOML (`[[licenses]]`), or `MessagePack`.
///
/// # Errors
///
/// Returns [`FoldError`] if the bytes do not match the requested or auto-detected snapshot format.
pub fn load_snapshot_bytes(bytes: &[u8], format_hint: Option<Format>) -> Result<LicenseData, FoldError> {
	match format_hint {
		Some(Format::Toml) => parse_toml_bytes(bytes),
		Some(Format::Json) => parse_json_bytes(bytes),
		Some(Format::Msgpack) => Ok(rmp_serde::from_slice::<LicenseData>(bytes)?),
		None => {
			if let Ok(records) = parse_json_bytes(bytes) {
				return Ok(records);
			}
			if let Ok(records) = parse_toml_bytes(bytes) {
				return Ok(records);
			}
			Ok(rmp_serde::from_slice::<LicenseData>(bytes)?)
		}
	}
}

/// Loads a [`LicenseData`] snapshot from disk, inferring [`Format`] from the file extension when recognized.
///
/// # Errors
///
/// Returns [`FoldError::Io`] if `path` cannot be read, or a format decoding error if parsing fails.
pub fn load_snapshot_file(path: &Path) -> Result<LicenseData, FoldError> {
	let bytes = fs::read(path)?;
	let hint = match path
		.extension()
		.and_then(|s| s.to_str())
		.map(str::to_ascii_lowercase)
		.as_deref()
	{
		Some("toml") => Some(Format::Toml),
		Some("json") => Some(Format::Json),
		Some("msgpack" | "mpk" | "rmp") => Some(Format::Msgpack),
		_ => None,
	};
	load_snapshot_bytes(&bytes, hint)
}

fn parse_toml_bytes(bytes: &[u8]) -> Result<LicenseData, FoldError> {
	let text = decode_text_bytes(bytes)?;
	let trimmed = text.trim_start_matches('\u{feff}');
	let doc: LicenseDocument = toml::from_str(trimmed).map_err(FoldError::DeserializeToml)?;
	Ok(doc.licenses)
}

fn parse_json_bytes(bytes: &[u8]) -> Result<LicenseData, FoldError> {
	if let Ok(direct) = serde_json::from_slice::<LicenseData>(bytes) {
		return Ok(direct);
	}
	let records = parse_licenses_bytes(bytes)?;
	Ok(records.into_iter().map(LicenseDatum::from).collect())
}
