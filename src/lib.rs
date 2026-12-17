//! Multi-repository Cargo & Node.js dependency license aggregator ("folder") with TOML, JSON, and `MessagePack` output.
//!
//! `fold-license` scans multiple directories matched by glob patterns (`-i "services/*" -i "apps/**"`),
//! collects Rust (`Cargo.toml` via `cargo metadata`) and Node.js (`package.json` / `node_modules` across npm, pnpm,
//! yarn, and bun) dependency metadata using [`extrude_licenses`], folds duplicate `(name, version)` entries while
//! tracking which projects contributed each package (`from`), and serializes the unified dataset to **TOML**
//! (`[[licenses]]`), **JSON** (`[...]`), or **`MessagePack`**.
//!
//! ## Ecosystem Synergy with `extrude-licenses`
//!
//! - Use **`fold-license`** to aggregate and deduplicate licenses across many repositories, globbed monorepo subtrees,
//!   or separate CI build jobs (`--merge backend.msgpack --merge frontend.json`) into a single machine-readable artifact.
//! - Pipe **`fold-license -f json --include-license-text`** directly into **`extrude-licenses - --preset notices-md`**
//!   (or `html` / `notices-txt` / CI `--deny-license` policy gates) to render human-facing legal notices!
//!
//! ## Library Example
//!
//! ```rust
//! use fold_license::{
//!     conf::Format,
//!     converter::{encode_licenses, fold_license_records, load_snapshot_bytes},
//!     license_type::LicenseDatum,
//! };
//!
//! let raw = vec![
//!     LicenseDatum {
//!         name: String::from("serde"),
//!         version: String::from("1.0.228"),
//!         license: String::from("MIT OR Apache-2.0"),
//!         from: String::from("service-api"),
//!         ..LicenseDatum::default()
//!     },
//!     LicenseDatum {
//!         name: String::from("serde"),
//!         version: String::from("1.0.228"),
//!         authors: String::from("Erick Tryzelaar, David Tolnay"),
//!         license: String::from("MIT OR Apache-2.0"),
//!         from: String::from("service-worker"),
//!         ..LicenseDatum::default()
//!     },
//! ];
//!
//! let folded = fold_license_records(raw);
//! assert_eq!(folded.len(), 1);
//! assert_eq!(folded[0].from, "service-api, service-worker");
//! assert_eq!(folded[0].authors, "Erick Tryzelaar, David Tolnay");
//!
//! let toml_bytes = encode_licenses(&folded, Format::Toml, true).unwrap();
//! let roundtrip = load_snapshot_bytes(&toml_bytes, Some(Format::Toml)).unwrap();
//! assert_eq!(folded, roundtrip);
//! ```

use retrieve::retrieve;

retrieve! {
	pub mod conf, converter, error, license_type, logger, retriever;
}

pub use crate::{
	conf::{Args, Conf, Format},
	error::FoldError,
	license_type::{LicenseData, LicenseDatum, LicenseDocument},
};
