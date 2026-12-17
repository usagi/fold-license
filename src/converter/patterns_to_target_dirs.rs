//! Expands glob patterns (`-i` / `in = [...]`) into sorted, deduplicated target directories.

use std::{
	collections::BTreeSet,
	env,
	path::{Component, Path, PathBuf},
};

use crate::conf::Conf;

/// Resolves all glob patterns in `conf.in` into normalized, sorted, deduplicated directory paths.
///
/// Symlinks and regular files are skipped; invalid glob patterns or missing matches are logged as warnings/errors.
#[must_use]
pub fn patterns_to_target_dirs(conf: &Conf) -> Vec<PathBuf> {
	let base_dir = env::current_dir().ok();
	let mut unique_dirs = BTreeSet::new();

	for pattern in conf.r#in.as_deref().unwrap_or_default() {
		let paths = match glob::glob(pattern.as_str()) {
			Ok(paths) => {
				log::debug!("resolved glob pattern `{pattern}`.");
				paths
			}
			Err(err) => {
				log::error!("invalid glob pattern `{pattern}` (skipping): {err}");
				continue;
			}
		};

		let mut matched_in_pattern = 0_usize;
		for entry in paths {
			match entry {
				Ok(path) if path.is_symlink() => {
					log::trace!("skipping symlink `{}`.", path.display());
				}
				Ok(path) if path.is_file() => {
					log::trace!("skipping regular file `{}`.", path.display());
				}
				Ok(dir) if dir.is_dir() => {
					let normalized = if dir.is_absolute() {
						normalize_lexical_path(&dir)
					} else if let Some(cwd) = &base_dir {
						normalize_lexical_path(&cwd.join(&dir))
					} else {
						normalize_lexical_path(&dir)
					};
					unique_dirs.insert(normalized);
					matched_in_pattern += 1;
				}
				Ok(other) => {
					log::trace!("skipping non-directory entry `{}`.", other.display());
				}
				Err(err) => {
					log::warn!("glob traversal error in `{pattern}`: {err}");
				}
			}
		}

		match matched_in_pattern {
			0 => log::warn!("pattern `{pattern}` matched 0 directories."),
			1 => log::info!("pattern `{pattern}` matched 1 directory."),
			n => log::info!("pattern `{pattern}` matched {n} directories."),
		}
	}

	let targets: Vec<PathBuf> = unique_dirs.into_iter().collect();
	match targets.len() {
		0 => log::warn!("total target directories: 0."),
		1 => log::info!("total target directories: 1."),
		n => log::info!("total target directories: {n}."),
	}
	targets
}

/// Lexically normalizes `.` and `..` components without requiring filesystem `canonicalize` UNC prefixes on Windows.
#[must_use]
pub fn normalize_lexical_path(path: &Path) -> PathBuf {
	let mut out = PathBuf::new();
	for comp in path.components() {
		match comp {
			Component::CurDir => {}
			Component::ParentDir => {
				if !out.pop() {
					out.push(comp.as_os_str());
				}
			}
			Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
				out.push(comp.as_os_str());
			}
		}
	}
	if out.as_os_str().is_empty() {
		PathBuf::from(".")
	} else {
		out
	}
}
