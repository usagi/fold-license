//! Glob directory resolution, multi-source license folding, snapshot loading, and TOML/JSON/`MessagePack` output.

use retrieve::retrieve;

retrieve! {
	mod pub use licenses_to_output, patterns_to_target_dirs, snapshot, target_dirs_to_licenses;
}
