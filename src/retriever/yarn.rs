//! Backwards-compatible Yarn entrypoints and Yarn Classic (`v1`) `yarn licenses --json list` table parser.

use std::{collections::HashMap, path::Path, process::Command};

use extrude_licenses::ScanOptions;
use serde::Deserialize;

use super::node::node_in_dir;
use crate::license_type::LicenseDatum;

/// Column name for package name in Yarn Classic `yarn licenses --json list`.
pub const KEY_NAME: &str = "Name";
/// Column name for package version in Yarn Classic `yarn licenses --json list`.
pub const KEY_VERSION: &str = "Version";
/// Column name for vendor/author name in Yarn Classic `yarn licenses --json list`.
pub const KEY_VENDOR_NAME: &str = "VendorName";
/// Column name for vendor/author URL in Yarn Classic `yarn licenses --json list`.
pub const KEY_VENDOR_URL: &str = "VendorUrl";
/// Column name for repository URL in Yarn Classic `yarn licenses --json list`.
pub const KEY_URL: &str = "URL";
/// Column name for SPDX license in Yarn Classic `yarn licenses --json list`.
pub const KEY_LICENSE: &str = "License";

/// Outer JSON envelope emitted by Yarn Classic `yarn licenses --json --no-progress list`.
#[derive(Deserialize, Debug, Clone)]
pub struct YarnLicenses {
	/// Yarn event type (`"table"`).
	pub r#type: String,
	/// Table header and row data.
	pub data: YarnLicensesData,
}

/// Table payload inside [`YarnLicenses`].
#[derive(Deserialize, Debug, Clone)]
pub struct YarnLicensesData {
	/// Column headers.
	pub head: Vec<String>,
	/// Row cells matching `head`.
	pub body: Vec<Vec<String>>,
}

/// Parses Yarn Classic (`v1`) `yarn licenses --json --no-progress list` output bytes into [`LicenseDatum`] items.
///
/// Handles both single-JSON output and NDJSON streams (selecting the `"table"` line).
#[must_use]
pub fn parse_yarn_v1_licenses_json(stdout: &[u8], origin_label: &str) -> Option<Vec<LicenseDatum>> {
	let text = std::str::from_utf8(stdout).ok()?;
	let yl: YarnLicenses = text
		.lines()
		.map(str::trim)
		.filter(|line| !line.is_empty())
		.find_map(|line| {
			let parsed = serde_json::from_str::<YarnLicenses>(line).ok()?;
			(parsed.r#type == "table").then_some(parsed)
		})
		.or_else(|| serde_json::from_str::<YarnLicenses>(text.trim()).ok())?;

	let header: HashMap<&str, usize> = yl.data.head.iter().enumerate().map(|(idx, key)| (key.as_str(), idx)).collect();

	let idx_name = *header.get(KEY_NAME)?;
	let idx_version = *header.get(KEY_VERSION)?;
	let idx_vendor_name = *header.get(KEY_VENDOR_NAME)?;
	let idx_vendor_url = *header.get(KEY_VENDOR_URL)?;
	let idx_url = *header.get(KEY_URL)?;
	let idx_license = *header.get(KEY_LICENSE)?;
	let required_len = [idx_name, idx_version, idx_vendor_name, idx_vendor_url, idx_url, idx_license]
		.into_iter()
		.max()
		.unwrap_or(0)
		+ 1;

	let mut out = Vec::with_capacity(yl.data.body.len());
	for row in yl.data.body {
		if row.len() < required_len {
			continue;
		}
		let authors = match (row[idx_vendor_name].as_str(), row[idx_vendor_url].as_str()) {
			("Unknown" | "", "Unknown" | "") => String::new(),
			("Unknown" | "", url) => format!("<{url}>"),
			(name, "Unknown" | "") => name.to_owned(),
			(name, url) => format!("{name} <{url}>"),
		};
		let repository = if row[idx_url] == "Unknown" {
			String::new()
		} else {
			row[idx_url].clone()
		};
		let license = if row[idx_license] == "Unknown" {
			String::new()
		} else {
			row[idx_license].clone()
		};
		out.push(LicenseDatum {
			name: row[idx_name].clone(),
			version: row[idx_version].clone(),
			authors,
			repository,
			license,
			from: origin_label.to_owned(),
			description: String::new(),
			license_file: String::new(),
			license_text: String::new(),
		});
	}
	Some(out)
}

pub(crate) fn yarn_cli_in_dir(dir: &Path) -> Vec<LicenseDatum> {
	let origin_label = dir.file_name().and_then(|s| s.to_str()).unwrap_or("yarn");
	match Command::new("yarn")
		.current_dir(dir)
		.args(["licenses", "--json", "--no-progress", "list"])
		.output()
	{
		Ok(output) if output.status.success() => parse_yarn_v1_licenses_json(&output.stdout, origin_label).unwrap_or_default(),
		Ok(_) | Err(_) => Vec::new(),
	}
}

/// Backwards-compatible alias for [`node_in_dir`] scanning the current directory (`.`).
#[must_use]
pub fn yarn() -> Vec<LicenseDatum> {
	node_in_dir(Path::new("."), ScanOptions::default(), false)
}
