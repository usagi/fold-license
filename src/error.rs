//! Error types for `fold-license`.

use std::{fmt, io};

/// Unified error type returned by `fold-license` configuration, snapshot loading, and serialization routines.
#[derive(Debug)]
pub enum FoldError {
	/// Filesystem or standard stream I/O error.
	Io(io::Error),
	/// Failed to parse a TOML configuration file (`-c` / `--conf`).
	ConfigToml(toml::de::Error),
	/// Failed to serialize folded licenses as TOML.
	SerializeToml(toml::ser::Error),
	/// Failed to deserialize a TOML license snapshot (`[[licenses]]`).
	DeserializeToml(toml::de::Error),
	/// Failed to serialize or deserialize JSON license data.
	Json(serde_json::Error),
	/// Failed to encode `MessagePack` license data.
	MsgpackEncode(rmp_serde::encode::Error),
	/// Failed to decode `MessagePack` license data.
	MsgpackDecode(rmp_serde::decode::Error),
	/// Invalid glob pattern supplied to `-i` / `--in`.
	GlobPattern {
		/// The offending glob pattern string.
		pattern: String,
		/// Underlying `glob::PatternError`.
		source: glob::PatternError,
	},
	/// Error returned by the underlying `extrude-licenses` scanner or JSON parser.
	Extrude(extrude_licenses::ExtrudeError),
}

impl fmt::Display for FoldError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Io(err) => write!(f, "I/O error: {err}"),
			Self::ConfigToml(err) => write!(f, "failed to parse TOML configuration: {err}"),
			Self::SerializeToml(err) => write!(f, "failed to serialize TOML output: {err}"),
			Self::DeserializeToml(err) => write!(f, "failed to parse TOML license snapshot: {err}"),
			Self::Json(err) => write!(f, "JSON serialization error: {err}"),
			Self::MsgpackEncode(err) => write!(f, "MessagePack encoding error: {err}"),
			Self::MsgpackDecode(err) => write!(f, "MessagePack decoding error: {err}"),
			Self::GlobPattern { pattern, source } => write!(f, "invalid glob pattern `{pattern}`: {source}"),
			Self::Extrude(err) => write!(f, "{err}"),
		}
	}
}

impl std::error::Error for FoldError {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		match self {
			Self::Io(err) => Some(err),
			Self::ConfigToml(err) | Self::DeserializeToml(err) => Some(err),
			Self::SerializeToml(err) => Some(err),
			Self::Json(err) => Some(err),
			Self::MsgpackEncode(err) => Some(err),
			Self::MsgpackDecode(err) => Some(err),
			Self::GlobPattern { source, .. } => Some(source),
			Self::Extrude(err) => Some(err),
		}
	}
}

impl From<io::Error> for FoldError {
	fn from(err: io::Error) -> Self {
		Self::Io(err)
	}
}

impl From<serde_json::Error> for FoldError {
	fn from(err: serde_json::Error) -> Self {
		Self::Json(err)
	}
}

impl From<rmp_serde::encode::Error> for FoldError {
	fn from(err: rmp_serde::encode::Error) -> Self {
		Self::MsgpackEncode(err)
	}
}

impl From<rmp_serde::decode::Error> for FoldError {
	fn from(err: rmp_serde::decode::Error) -> Self {
		Self::MsgpackDecode(err)
	}
}

impl From<extrude_licenses::ExtrudeError> for FoldError {
	fn from(err: extrude_licenses::ExtrudeError) -> Self {
		Self::Extrude(err)
	}
}
