//! Node.js (`package.json` / `node_modules`) license retriever across npm, pnpm, yarn, and bun.

use std::path::Path;

use extrude_licenses::{ScanOptions, collect_node_project};

use super::yarn::yarn_cli_in_dir;
use crate::license_type::LicenseDatum;

/// Collects Node.js dependencies in `dir` directly via `node_modules` (npm, pnpm, yarn, bun),
/// falling back to `yarn licenses list` only when `node_modules` is absent and `yarn.lock` is present.
#[must_use]
pub fn node_in_dir(dir: &Path, options: ScanOptions, include_license_text: bool) -> Vec<LicenseDatum> {
	let has_pkg_json = dir.join("package.json").is_file();
	let has_node_modules = dir.join("node_modules").is_dir();

	if !has_pkg_json && !has_node_modules {
		log::trace!("neither package.json nor node_modules in `{}`, skipping node scan.", dir.display());
		return Vec::new();
	}

	match collect_node_project(dir, options) {
		Ok(records) if !records.is_empty() => records
			.into_iter()
			.map(|rec| LicenseDatum::from_extrude_record(rec, include_license_text))
			.collect(),
		Ok(_) => {
			if !has_node_modules && dir.join("yarn.lock").is_file() {
				log::debug!(
					"no `node_modules` in `{}`; attempting legacy `yarn licenses` fallback.",
					dir.display()
				);
				yarn_cli_in_dir(dir)
			} else {
				Vec::new()
			}
		}
		Err(err) => {
			log::warn!("node scan failed for `{}`: {err}", dir.display());
			Vec::new()
		}
	}
}

/// Collects Node.js dependencies for the current directory (`.`).
#[must_use]
pub fn node() -> Vec<LicenseDatum> {
	node_in_dir(Path::new("."), ScanOptions::default(), false)
}
