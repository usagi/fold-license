//! Core license record types and TOML document wrapper.

use extrude_licenses::LicenseRecord;
use serde::{Deserialize, Deserializer, Serialize};

/// Normalized dependency license entry collected and deduplicated ("folded") across one or more repositories.
///
/// Compatible out-of-the-box with `extrude-licenses` (`--preset notices-md`, `html`, `md-table`, etc.).
#[derive(Serialize, Deserialize, Default, Debug, Hash, PartialEq, Eq, Clone)]
pub struct LicenseDatum {
	/// Package or crate name (e.g. `"serde"` or `"@msgpack/msgpack"`).
	pub name: String,
	/// Semantic version string.
	#[serde(default, deserialize_with = "null_to_default")]
	pub version: String,
	/// Normalized comma-separated author/publisher list.
	#[serde(default, deserialize_with = "null_to_default")]
	pub authors: String,
	/// Source repository or homepage URL.
	#[serde(default, deserialize_with = "null_to_default")]
	pub repository: String,
	/// SPDX license expression or license identifier(s).
	#[serde(default, deserialize_with = "null_to_default")]
	pub license: String,
	/// Comma-separated list of source projects/ecosystems that contributed this dependency.
	#[serde(default, deserialize_with = "null_to_default")]
	pub from: String,
	/// Package summary description, when available.
	#[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "null_to_default")]
	pub description: String,
	/// Discovered license file path, when available.
	#[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "null_to_default")]
	pub license_file: String,
	/// Full `LICENSE*` / `COPYING*` / `NOTICE*` text when `--include-license-text` is enabled.
	#[serde(default, skip_serializing_if = "String::is_empty", deserialize_with = "null_to_default")]
	pub license_text: String,
}

impl LicenseDatum {
	/// Sets [`Self::from`] and returns the updated [`LicenseDatum`].
	#[must_use]
	pub fn with_from(mut self, from: &str) -> Self {
		from.clone_into(&mut self.from);
		self
	}

	/// Converts an [`extrude_licenses::LicenseRecord`] into a [`LicenseDatum`], optionally retaining full license text.
	#[must_use]
	pub fn from_extrude_record(mut record: LicenseRecord, include_license_text: bool) -> Self {
		if !include_license_text {
			record.license_text.clear();
		}
		Self {
			name: record.name,
			version: record.version,
			authors: record.authors,
			repository: record.repository,
			license: record.license,
			from: record.from,
			description: record.description,
			license_file: record.license_file,
			license_text: record.license_text,
		}
	}

	/// Fills empty metadata fields from `other` and folds any distinct `from` origin tags into a sorted,
	/// deduplicated `", "`-separated list.
	pub fn merge_from(&mut self, other: &Self) {
		if self.authors.is_empty() && !other.authors.is_empty() {
			self.authors.clone_from(&other.authors);
		}
		if self.repository.is_empty() && !other.repository.is_empty() {
			self.repository.clone_from(&other.repository);
		}
		if self.license.is_empty() && !other.license.is_empty() {
			self.license.clone_from(&other.license);
		}
		if self.description.is_empty() && !other.description.is_empty() {
			self.description.clone_from(&other.description);
		}
		if self.license_file.is_empty() && !other.license_file.is_empty() {
			self.license_file.clone_from(&other.license_file);
		}
		if self.license_text.is_empty() && !other.license_text.is_empty() {
			self.license_text.clone_from(&other.license_text);
		}

		if !other.from.is_empty() {
			if self.from.is_empty() {
				self.from.clone_from(&other.from);
			} else if self.from != other.from {
				let mut origins: Vec<&str> = self
					.from
					.split(',')
					.chain(other.from.split(','))
					.map(str::trim)
					.filter(|s| !s.is_empty())
					.collect();
				origins.sort_unstable();
				origins.dedup();
				self.from = origins.join(", ");
			}
		}
	}
}

impl From<LicenseRecord> for LicenseDatum {
	fn from(record: LicenseRecord) -> Self {
		Self::from_extrude_record(record, true)
	}
}

impl From<LicenseDatum> for LicenseRecord {
	fn from(datum: LicenseDatum) -> Self {
		Self {
			name: datum.name,
			version: datum.version,
			authors: datum.authors,
			repository: datum.repository,
			license: datum.license,
			license_file: datum.license_file,
			license_text: datum.license_text,
			description: datum.description,
			from: datum.from,
		}
	}
}

/// Ordered collection of folded [`LicenseDatum`] entries.
pub type LicenseData = Vec<LicenseDatum>;

/// Root table wrapper (`[[licenses]]`) used when serializing and deserializing TOML documents.
///
/// TOML requires a top-level table rather than a bare top-level array; wrapping `licenses` in
/// [`LicenseDocument`] ensures valid TOML 1.0/1.1 output and round-trip deserialization.
#[derive(Serialize, Deserialize, Default, Debug, PartialEq, Eq, Clone)]
pub struct LicenseDocument {
	/// Folded license entries (`[[licenses]]` in TOML).
	#[serde(default)]
	pub licenses: LicenseData,
}

fn null_to_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
	T: Default + Deserialize<'de>,
	D: Deserializer<'de>,
{
	let opt = Option::deserialize(d)?;
	Ok(opt.unwrap_or_default())
}
