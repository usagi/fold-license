//! Command-line argument definitions (`clap` v4).

use clap::Parser;

use super::Format;

/// Command-line arguments for `fold-license`.
#[allow(clippy::struct_excessive_bools)]
#[derive(Parser, Debug, Clone, Default)]
#[command(author, version, about, long_about = None)]
pub struct Args {
	/// Path to a TOML configuration file (e.g. `-c conf.toml`). CLI flags override file values.
	#[arg(short, long)]
	pub conf: Option<String>,

	/// Output serialization format (`toml`, `json`, or `msgpack`).
	#[arg(short, long, value_enum)]
	pub format: Option<Format>,

	/// Input directory glob pattern(s) to scan (repeatable: `-i services/* -i apps/*`).
	/// Defaults to `.` when neither `-i`, `-m`, nor `-c` specifies inputs.
	#[arg(short = 'i', long = "in")]
	pub r#in: Vec<String>,

	/// Pre-existing license snapshot file(s) (`.json`, `.toml`, `.msgpack`) to fold into the output.
	#[arg(short = 'm', long = "merge")]
	pub merge: Vec<String>,

	/// Write output to this file path instead of `stdout`.
	#[arg(short, long)]
	pub out: Option<String>,

	/// Silence diagnostic log messages on `stderr`.
	#[arg(short, long)]
	pub silent: bool,

	/// Pretty-print text output (`toml` or `json`).
	#[arg(short, long)]
	pub pretty: bool,

	/// Scan Rust (`Cargo.toml`) projects via `cargo metadata`.
	/// (If neither `--cargo` nor `--node`/`--yarn` is specified, both are enabled automatically.)
	#[arg(long)]
	pub cargo: bool,

	/// Scan Node.js (`package.json` / `node_modules`) projects across npm, pnpm, yarn, and bun.
	/// (`--yarn` is accepted as a backwards-compatible alias.)
	#[arg(long, visible_alias = "yarn")]
	pub node: bool,

	/// Embed full `LICENSE*` / `COPYING*` / `NOTICE*` texts into `license_text` (ideal for piping into `extrude-licenses`).
	#[arg(long)]
	pub include_license_text: bool,

	/// Include Cargo `[dev-dependencies]` during project scans.
	#[arg(long)]
	pub include_dev: bool,

	/// Include Cargo `[build-dependencies]` during project scans.
	#[arg(long)]
	pub include_build: bool,

	/// Include workspace root package(s) themselves in the output.
	#[arg(long)]
	pub include_root: bool,
}

impl Args {
	/// Parses command-line arguments from [`std::env::args_os`].
	#[must_use]
	pub fn init() -> Self {
		Self::parse()
	}
}
