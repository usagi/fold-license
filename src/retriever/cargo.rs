//! Rust (`Cargo.toml`) license retriever powered by `extrude-licenses` (`cargo metadata`).

use std::path::Path;

use extrude_licenses::{ScanOptions, collect_cargo_project};

use crate::license_type::LicenseDatum;

/// Collects Rust dependencies for the `Cargo.toml` located in `dir` without changing the process working directory.
#[must_use]
pub fn cargo_in_dir(dir: &Path, options: ScanOptions, include_license_text: bool) -> Vec<LicenseDatum> {
	let manifest_path = dir.join("Cargo.toml");
	if !manifest_path.is_file() {
		log::trace!("no Cargo.toml in `{}`, skipping cargo scan.", dir.display());
		return Vec::new();
	}

	match collect_cargo_project(&manifest_path, options) {
		Ok(records) => records
			.into_iter()
			.map(|rec| LicenseDatum::from_extrude_record(rec, include_license_text))
			.collect(),
		Err(err) => {
			log::warn!("cargo scan failed for `{}`: {err}", manifest_path.display());
			Vec::new()
		}
	}
}

/// Collects Rust dependencies for the current directory (`.`).
#[must_use]
pub fn cargo() -> Vec<LicenseDatum> {
	cargo_in_dir(Path::new("."), ScanOptions::default(), false)
}
