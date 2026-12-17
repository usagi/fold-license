//! Lightweight `stderr` logger so `stdout` remains pure for piping into downstream tools (e.g. `extrude-licenses`).

use std::io::Write;

use log::{LevelFilter, Log, Metadata, Record};

struct StderrLogger;

static LOGGER: StderrLogger = StderrLogger;

impl Log for StderrLogger {
	fn enabled(&self, metadata: &Metadata<'_>) -> bool {
		metadata.level() <= log::max_level()
	}

	fn log(&self, record: &Record<'_>) {
		if self.enabled(record.metadata()) {
			let _ = writeln!(std::io::stderr(), "[{}] {}", record.level(), record.args());
		}
	}

	fn flush(&self) {
		let _ = std::io::stderr().flush();
	}
}

/// Initializes the built-in `stderr` logger at the given [`LevelFilter`].
///
/// Safe to call more than once (subsequent calls update [`log::set_max_level`]).
pub fn init_stderr_logger(level: LevelFilter) {
	let _ = log::set_logger(&LOGGER);
	log::set_max_level(level);
}
