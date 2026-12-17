//! Encodes folded [`LicenseDatum`] slices to TOML (`[[licenses]]`), JSON (`[...]`), or `MessagePack`.

use std::io::Write;

use write_to_file::WriteToFile;

use crate::{
	conf::Format,
	error::FoldError,
	license_type::{LicenseDatum, LicenseDocument},
};

/// Serializes `licenses` into an in-memory byte buffer using `format` and `pretty`.
///
/// - [`Format::Toml`] wraps entries in [`LicenseDocument`] (`[[licenses]]`), guaranteeing valid TOML 1.0/1.1 output.
/// - [`Format::Json`] emits a top-level JSON array (`[...]`) compatible with `extrude-licenses`.
/// - [`Format::Msgpack`] emits self-describing named-map `MessagePack` (`rmp_serde::to_vec_named`).
///
/// # Errors
///
/// Returns [`FoldError`] if serialization fails.
pub fn encode_licenses(licenses: &[LicenseDatum], format: Format, pretty: bool) -> Result<Vec<u8>, FoldError> {
	match format {
		Format::Msgpack => Ok(rmp_serde::to_vec_named(licenses)?),
		Format::Json => {
			let mut text = if pretty {
				serde_json::to_string_pretty(licenses)?
			} else {
				serde_json::to_string(licenses)?
			};
			text.push('\n');
			Ok(text.into_bytes())
		}
		Format::Toml => {
			let doc = LicenseDocument {
				licenses: licenses.to_vec(),
			};
			let text = if pretty {
				toml::to_string_pretty(&doc).map_err(FoldError::SerializeToml)?
			} else {
				toml::to_string(&doc).map_err(FoldError::SerializeToml)?
			};
			Ok(text.into_bytes())
		}
	}
}

/// Serializes `licenses` and writes the output either to `out` (file path) or to `stdout`.
///
/// # Errors
///
/// Returns [`FoldError`] if serialization or output I/O fails.
pub fn licenses_to_output(licenses: &[LicenseDatum], format: Format, pretty: bool, out: Option<String>) -> Result<(), FoldError> {
	let payload = encode_licenses(licenses, format, pretty)?;
	if let Some(path) = out {
		payload.write_to_file(path)?;
	} else {
		let mut stdout = std::io::stdout().lock();
		stdout.write_all(&payload)?;
		stdout.flush()?;
	}
	Ok(())
}
