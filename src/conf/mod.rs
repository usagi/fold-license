//! Runtime configuration combining TOML config files (`-c`) and CLI flags.

pub mod args;

use std::{collections::BTreeSet, fmt, fs, str::FromStr};

use clap::ValueEnum;
use extrude_licenses::ScanOptions;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::error::FoldError;

pub use self::args::Args;

/// Output serialization format supported by `fold-license`.
#[derive(ValueEnum, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
	/// JSON top-level array (`[...]`), ready to pipe directly into `extrude-licenses -`.
	Json,
	/// TOML document with `[[licenses]]` array-of-tables (default).
	#[default]
	Toml,
	/// Self-describing binary `MessagePack` array of named maps.
	Msgpack,
}

impl Format {
	/// Canonical lowercase name (`"json"`, `"toml"`, `"msgpack"`).
	#[must_use]
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Json => "json",
			Self::Toml => "toml",
			Self::Msgpack => "msgpack",
		}
	}
}

impl fmt::Display for Format {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(self.as_str())
	}
}

impl FromStr for Format {
	type Err = String;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		match s.trim().to_ascii_lowercase().as_str() {
			"json" => Ok(Self::Json),
			"toml" => Ok(Self::Toml),
			"msgpack" | "messagepack" | "rmp" | "mpk" => Ok(Self::Msgpack),
			other => Err(format!("unsupported format `{other}` (expected `toml`, `json`, or `msgpack`)")),
		}
	}
}

impl Serialize for Format {
	fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
		serializer.serialize_str(self.as_str())
	}
}

impl<'de> Deserialize<'de> for Format {
	fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
		let raw = String::deserialize(deserializer)?;
		raw.parse().map_err(de::Error::custom)
	}
}

/// Resolved configuration combining optional TOML configuration file fields and CLI overrides.
#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq, Eq)]
pub struct Conf {
	/// Output format (`toml`, `json`, `msgpack`).
	pub format: Option<Format>,
	/// Directory glob pattern(s) to scan (`in = [...]` in TOML).
	pub r#in: Option<Vec<String>>,
	/// Pre-existing snapshot file path(s) (`.json`, `.toml`, `.msgpack`) to merge.
	pub merge: Option<Vec<String>>,
	/// Optional output file path (`stdout` when `None`).
	pub out: Option<String>,
	/// Suppress `stderr` diagnostic logs when `Some(true)`.
	pub silent: Option<bool>,
	/// Pretty-print text output (`toml` / `json`) when `Some(true)`.
	pub pretty: Option<bool>,
	/// Enable Rust (`Cargo.toml`) scanning.
	pub cargo: Option<bool>,
	/// Enable Node.js (`package.json` / `node_modules`) scanning.
	pub node: Option<bool>,
	/// Legacy alias for [`Self::node`] (`yarn = true` in `v1.0` config files).
	pub yarn: Option<bool>,
	/// Embed full `LICENSE*` / `COPYING*` / `NOTICE*` texts into `license_text`.
	pub include_license_text: Option<bool>,
	/// Include Cargo `[dev-dependencies]`.
	pub include_dev: Option<bool>,
	/// Include Cargo `[build-dependencies]`.
	pub include_build: Option<bool>,
	/// Include root workspace package(s) themselves.
	pub include_root: Option<bool>,
}

impl Conf {
	/// Parses CLI arguments and merges them onto any `-c` / `--conf` TOML configuration file.
	///
	/// # Errors
	///
	/// Returns [`FoldError::Io`] if the config file cannot be read, or [`FoldError::ConfigToml`] if invalid.
	pub fn init() -> Result<Self, FoldError> {
		Self::from_args(Args::init())
	}

	/// Parses a [`Conf`] directly from a TOML string.
	///
	/// # Errors
	///
	/// Returns [`FoldError::ConfigToml`] if the TOML syntax or schema is invalid.
	pub fn from_toml_str(source: &str) -> Result<Self, FoldError> {
		toml::from_str::<Self>(source).map_err(FoldError::ConfigToml)
	}

	/// Builds a [`Conf`] from pre-parsed [`Args`], loading `args.conf` if specified.
	///
	/// # Errors
	///
	/// Returns [`FoldError::Io`] or [`FoldError::ConfigToml`] if `args.conf` fails to load.
	pub fn from_args(args: Args) -> Result<Self, FoldError> {
		let had_conf_file = args.conf.is_some();
		let mut conf = match args.conf {
			Some(conf_path) => {
				let content = fs::read_to_string(conf_path)?;
				Self::from_toml_str(&content)?
			}
			None => Self::default(),
		};

		let merged_in: Vec<String> = conf
			.r#in
			.take()
			.unwrap_or_default()
			.into_iter()
			.chain(args.r#in)
			.collect::<BTreeSet<_>>()
			.into_iter()
			.collect();

		let merged_files: Vec<String> = conf
			.merge
			.take()
			.unwrap_or_default()
			.into_iter()
			.chain(args.merge)
			.collect::<BTreeSet<_>>()
			.into_iter()
			.collect();

		if merged_in.is_empty() && merged_files.is_empty() && !had_conf_file {
			conf.r#in = Some(vec![String::from(".")]);
		} else if !merged_in.is_empty() {
			conf.r#in = Some(merged_in);
		}

		if !merged_files.is_empty() {
			conf.merge = Some(merged_files);
		}

		if let Some(out) = args.out {
			conf.out = Some(out);
		}
		if let Some(format) = args.format {
			conf.format = Some(format);
		}
		if args.silent {
			conf.silent = Some(true);
		}
		if args.pretty {
			conf.pretty = Some(true);
		}
		if args.cargo {
			conf.cargo = Some(true);
		}
		if args.node {
			conf.node = Some(true);
		}
		if args.include_license_text {
			conf.include_license_text = Some(true);
		}
		if args.include_dev {
			conf.include_dev = Some(true);
		}
		if args.include_build {
			conf.include_build = Some(true);
		}
		if args.include_root {
			conf.include_root = Some(true);
		}

		Ok(conf)
	}

	/// Returns `true` if Rust (`Cargo.toml`) scanning is enabled.
	///
	/// When neither `cargo` nor `node`/`yarn` is explicitly set, both ecosystems are enabled automatically.
	#[must_use]
	pub fn cargo_enabled(&self) -> bool {
		let explicit_node = self.node.or(self.yarn);
		match (self.cargo, explicit_node) {
			(Some(c), _) => c,
			(None, Some(true)) => false,
			(None, Some(false) | None) => true,
		}
	}

	/// Returns `true` if Node.js (`package.json` / `node_modules`) scanning is enabled.
	///
	/// Honors both [`Self::node`] and the backwards-compatible [`Self::yarn`] field.
	/// When neither `cargo` nor `node`/`yarn` is explicitly set, both ecosystems are enabled automatically.
	#[must_use]
	pub fn node_enabled(&self) -> bool {
		let explicit_node = self.node.or(self.yarn);
		match (explicit_node, self.cargo) {
			(Some(n), _) => n,
			(None, Some(true)) => false,
			(None, Some(false) | None) => true,
		}
	}

	/// Builds [`extrude_licenses::ScanOptions`] from this configuration.
	#[must_use]
	pub fn scan_options(&self) -> ScanOptions {
		ScanOptions {
			include_dev: self.include_dev.unwrap_or(false),
			include_build: self.include_build.unwrap_or(false),
			include_root: self.include_root.unwrap_or(false),
		}
	}

	/// Whether full `LICENSE*` / `COPYING*` / `NOTICE*` texts should be retained in each [`crate::LicenseDatum`].
	#[must_use]
	pub fn include_license_text_enabled(&self) -> bool {
		self.include_license_text.unwrap_or(false)
	}
}
