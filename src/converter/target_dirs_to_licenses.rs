//! Scans target directories and merges snapshot files into a deduplicated, deterministically sorted [`LicenseData`].

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use crate::{
	conf::Conf,
	converter::snapshot::load_snapshot_file,
	license_type::{LicenseData, LicenseDatum},
	retriever,
};

/// Deduplicates `records` by `(name, version)` (merging missing fields and joining unique `from` origin tags)
/// and sorts deterministically by `(license, name, version)`.
#[must_use]
pub fn fold_license_records<I>(records: I) -> LicenseData
where
	I: IntoIterator<Item = LicenseDatum>,
{
	let mut by_pkg: BTreeMap<(String, String), LicenseDatum> = BTreeMap::new();
	for mut rec in records {
		by_pkg
			.entry((rec.name.clone(), rec.version.clone()))
			.and_modify(|existing| existing.merge_from(&rec))
			.or_insert_with(|| {
				// Normalize comma-separated `from` labels even on single records
				if rec.from.contains(',') {
					let mut origins: Vec<&str> = rec.from.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
					origins.sort_unstable();
					origins.dedup();
					rec.from = origins.join(", ");
				}
				rec
			});
	}

	let mut licenses: Vec<LicenseDatum> = by_pkg.into_values().collect();
	licenses.sort_by(|a, b| (&a.license, &a.name, &a.version).cmp(&(&b.license, &b.name, &b.version)));
	licenses
}

/// Collects dependency licenses across all `target_dirs` (without mutating the process working directory),
/// folds any `conf.merge` snapshot files, and returns a deduplicated, sorted [`LicenseData`].
#[must_use]
pub fn target_dirs_to_licenses(target_dirs: &[PathBuf], conf: &Conf) -> LicenseData {
	let enabled_cargo = conf.cargo_enabled();
	let enabled_node = conf.node_enabled();
	let scan_options = conf.scan_options();
	let include_text = conf.include_license_text_enabled();

	let mut raw_records = Vec::new();

	for dir in target_dirs {
		log::debug!("scanning directory `{}`.", dir.display());

		if enabled_cargo {
			let mut from_cargo = retriever::cargo_in_dir(dir, scan_options, include_text);
			match from_cargo.len() {
				0 => log::trace!("  cargo: 0 licenses in `{}`.", dir.display()),
				1 => log::info!("  cargo: collected 1 license from `{}`.", dir.display()),
				n => log::info!("  cargo: collected {n} licenses from `{}`.", dir.display()),
			}
			raw_records.append(&mut from_cargo);
		}

		if enabled_node {
			let mut from_node = retriever::node_in_dir(dir, scan_options, include_text);
			match from_node.len() {
				0 => log::trace!("  node: 0 licenses in `{}`.", dir.display()),
				1 => log::info!("  node: collected 1 license from `{}`.", dir.display()),
				n => log::info!("  node: collected {n} licenses from `{}`.", dir.display()),
			}
			raw_records.append(&mut from_node);
		}
	}

	for snapshot_path in conf.merge.as_deref().unwrap_or_default() {
		let path = Path::new(snapshot_path);
		match load_snapshot_file(path) {
			Ok(mut loaded) => {
				if !include_text {
					for item in &mut loaded {
						item.license_text.clear();
					}
				}
				log::info!("merged {} license record(s) from `{}`.", loaded.len(), path.display());
				raw_records.append(&mut loaded);
			}
			Err(err) => {
				log::error!("failed to load snapshot `{}`: {err}", path.display());
			}
		}
	}

	let folded = fold_license_records(raw_records);
	match folded.len() {
		0 => log::warn!("folded total: 0 unique licenses."),
		1 => log::info!("folded total: 1 unique license."),
		n => log::info!("folded total: {n} unique licenses."),
	}
	folded
}
