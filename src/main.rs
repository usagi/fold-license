//! `fold-license` CLI entrypoint.

use std::process::ExitCode;

use fold_license::{
	conf::Conf,
	converter::{licenses_to_output, patterns_to_target_dirs, target_dirs_to_licenses},
	error::FoldError,
	logger::init_stderr_logger,
};

fn run() -> Result<(), FoldError> {
	let conf = Conf::init()?;

	let log_level = if conf.silent.unwrap_or(false) {
		log::LevelFilter::Off
	} else {
		log::LevelFilter::Info
	};
	init_stderr_logger(log_level);

	let target_dirs = patterns_to_target_dirs(&conf);
	let licenses = target_dirs_to_licenses(&target_dirs, &conf);

	licenses_to_output(&licenses, conf.format.unwrap_or_default(), conf.pretty.unwrap_or(false), conf.out)
}

fn main() -> ExitCode {
	match run() {
		Ok(()) => ExitCode::SUCCESS,
		Err(err) => {
			eprintln!("error: {err}");
			ExitCode::FAILURE
		}
	}
}
