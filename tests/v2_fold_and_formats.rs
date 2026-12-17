use std::{
	env, fs,
	path::{Path, PathBuf},
};

use clap::Parser;
use extrude_licenses::{ExtrudeOptions, Preset, parse_licenses_bytes};
use fold_license::{
	Args, Conf, Format, LicenseDatum,
	converter::{encode_licenses, fold_license_records, load_snapshot_bytes, patterns_to_target_dirs, target_dirs_to_licenses},
	retriever::parse_yarn_v1_licenses_json,
};

struct TempDirGuard {
	path: PathBuf,
}

impl TempDirGuard {
	fn new(label: &str) -> Self {
		let unique = format!(
			"fold_license_test_{label}_{}_{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.unwrap()
				.as_nanos()
		);
		let path = env::temp_dir().join(unique);
		fs::create_dir_all(&path).unwrap();
		Self { path }
	}

	fn path(&self) -> &Path {
		&self.path
	}
}

impl Drop for TempDirGuard {
	fn drop(&mut self) {
		let _ = fs::remove_dir_all(&self.path);
	}
}

#[test]
fn toml_json_and_msgpack_roundtrip_including_optional_fields_and_empty_slices() {
	// Empty slice must NOT panic in TOML (fixes v1.0 top-level array crash)
	for fmt in [Format::Toml, Format::Json, Format::Msgpack] {
		for pretty in [false, true] {
			let bytes = encode_licenses(&[], fmt, pretty).unwrap();
			let decoded = load_snapshot_bytes(&bytes, Some(fmt)).unwrap();
			assert_eq!(decoded, Vec::new(), "empty roundtrip failed for {fmt:?} (pretty={pretty})");
		}
	}

	let sample = vec![
		LicenseDatum {
			name: String::from("@msgpack/msgpack"),
			version: String::from("2.8.0"),
			authors: String::from("FUJI Goro"),
			repository: String::from("https://github.com/msgpack/msgpack-javascript"),
			license: String::from("ISC"),
			from: String::from("web-frontend"),
			description: String::from("MessagePack for JavaScript / TypeScript"),
			license_file: String::from("LICENSE"),
			license_text: String::from("ISC License\nPermission to use, copy, modify..."),
		},
		LicenseDatum {
			name: String::from("serde"),
			version: String::from("1.0.228"),
			authors: String::from("Erick Tryzelaar, David Tolnay"),
			repository: String::from("https://github.com/serde-rs/serde"),
			license: String::from("MIT OR Apache-2.0"),
			from: String::from("api-server, worker"),
			description: String::new(),
			license_file: String::new(),
			license_text: String::new(),
		},
	];

	for fmt in [Format::Toml, Format::Json, Format::Msgpack] {
		for pretty in [false, true] {
			let encoded = encode_licenses(&sample, fmt, pretty).unwrap();
			let decoded_explicit = load_snapshot_bytes(&encoded, Some(fmt)).unwrap();
			assert_eq!(sample, decoded_explicit, "explicit roundtrip mismatch for {fmt:?}");

			let decoded_auto = load_snapshot_bytes(&encoded, None).unwrap();
			assert_eq!(sample, decoded_auto, "auto-detected roundtrip mismatch for {fmt:?}");
		}
	}
}

#[test]
fn config_parsing_case_insensitive_formats_and_ecosystem_auto_enable() {
	// Both lowercase `format = "toml"` (README) and PascalCase `format = "Toml"` (v1 example-conf.toml) must parse
	let conf_lower = Conf::from_toml_str(
		r#"
		format = "toml"
		in = ["services/*", "apps/*"]
		pretty = true
		yarn = true
		"#,
	)
	.unwrap();
	assert_eq!(conf_lower.format, Some(Format::Toml));
	assert!(
		!conf_lower.cargo_enabled(),
		"only yarn=true was specified, so cargo should be false"
	);
	assert!(conf_lower.node_enabled(), "yarn=true should enable node scanning");

	let conf_pascal = Conf::from_toml_str(r#"format = "MsgPack""#).unwrap();
	assert_eq!(conf_pascal.format, Some(Format::Msgpack));
	assert!(conf_pascal.cargo_enabled(), "default when neither is specified enables cargo");
	assert!(conf_pascal.node_enabled(), "default when neither is specified enables node");

	// CLI `--yarn` backwards-compatible alias and `--cargo` alone
	let args_yarn = Args::try_parse_from(["fold-license", "-i", ".", "--yarn", "-f", "json"]).unwrap();
	let conf_from_yarn = Conf::from_args(args_yarn).unwrap();
	assert!(!conf_from_yarn.cargo_enabled());
	assert!(conf_from_yarn.node_enabled());
	assert_eq!(conf_from_yarn.format, Some(Format::Json));

	let args_default = Args::try_parse_from(["fold-license"]).unwrap();
	let conf_default = Conf::from_args(args_default).unwrap();
	assert_eq!(conf_default.r#in.as_deref(), Some(&[String::from(".")][..]));
	assert!(conf_default.cargo_enabled());
	assert!(conf_default.node_enabled());
}

#[test]
fn multi_dir_node_scan_snapshot_merge_and_extrude_licenses_pipe_integration() {
	let tmp = TempDirGuard::new("multi_fold");
	let app_a = tmp.path().join("app-a");
	let app_b = tmp.path().join("app-b");

	// app-a has `@scope/ui@1.2.0` and `shared-util@0.5.0` (without authors)
	let a_scoped = app_a.join("node_modules").join("@scope").join("ui");
	let a_shared = app_a.join("node_modules").join("shared-util");
	fs::create_dir_all(&a_scoped).unwrap();
	fs::create_dir_all(&a_shared).unwrap();
	fs::write(app_a.join("package.json"), r#"{"name":"app-a","version":"0.1.0","private":true}"#).unwrap();
	fs::write(
		a_scoped.join("package.json"),
		r#"{"name":"@scope/ui","version":"1.2.0","license":"MIT","author":"UI Team","repository":"https://example.com/ui"}"#,
	)
	.unwrap();
	fs::write(a_scoped.join("LICENSE"), "MIT License - Copyright UI Team").unwrap();
	fs::write(
		a_shared.join("package.json"),
		r#"{"name":"shared-util","version":"0.5.0","license":"Apache-2.0"}"#,
	)
	.unwrap();

	// app-b also depends on `shared-util@0.5.0` (with author + LICENSE text!)
	let b_shared = app_b.join("node_modules").join("shared-util");
	fs::create_dir_all(&b_shared).unwrap();
	fs::write(app_b.join("package.json"), r#"{"name":"app-b","version":"0.1.0","private":true}"#).unwrap();
	fs::write(
		b_shared.join("package.json"),
		r#"{"name":"shared-util","version":"0.5.0","license":"Apache-2.0","author":"Core Devs"}"#,
	)
	.unwrap();
	fs::write(b_shared.join("LICENSE-APACHE"), "Apache License, Version 2.0").unwrap();

	// Also write a MsgPack snapshot from a simulated backend CI job
	let backend_snapshot_path = tmp.path().join("backend.msgpack");
	let backend_records = vec![LicenseDatum {
		name: String::from("tokio"),
		version: String::from("1.50.0"),
		authors: String::from("Tokio Contributors"),
		repository: String::from("https://github.com/tokio-rs/tokio"),
		license: String::from("MIT"),
		from: String::from("backend-service"),
		description: String::from("Event-driven non-blocking I/O platform"),
		license_file: String::from("LICENSE"),
		license_text: String::from("MIT License - Copyright Tokio Contributors"),
	}];
	fs::write(
		&backend_snapshot_path,
		encode_licenses(&backend_records, Format::Msgpack, false).unwrap(),
	)
	.unwrap();

	let cwd_before = env::current_dir().unwrap();
	let glob_pattern = format!("{}/app-*", tmp.path().to_string_lossy().replace('\\', "/"));
	let conf = Conf {
		format: Some(Format::Json),
		r#in: Some(vec![glob_pattern]),
		merge: Some(vec![backend_snapshot_path.to_string_lossy().into_owned()]),
		node: Some(true),
		cargo: Some(false),
		include_license_text: Some(true),
		silent: Some(true),
		..Conf::default()
	};

	let dirs = patterns_to_target_dirs(&conf);
	assert_eq!(dirs.len(), 2);

	let folded = target_dirs_to_licenses(&dirs, &conf);
	assert_eq!(env::current_dir().unwrap(), cwd_before, "working directory must never be mutated");
	assert_eq!(folded.len(), 3);

	let shared = folded.iter().find(|d| d.name == "shared-util").unwrap();
	assert_eq!(shared.authors, "Core Devs", "missing author in app-a merged from app-b");
	assert_eq!(shared.from, "app-a, app-b", "both projects recorded in folded `from`");
	assert!(shared.license_text.contains("Apache License, Version 2.0"));

	// Pipe JSON output directly into `extrude-licenses` NoticesMd preset!
	let json_output = encode_licenses(&folded, Format::Json, true).unwrap();
	let extrude_records = parse_licenses_bytes(&json_output).unwrap();
	assert_eq!(extrude_records.len(), 3);
	let notices_md = Preset::NoticesMd.render(&extrude_records, ExtrudeOptions::default()).unwrap();
	assert!(notices_md.contains("@scope/ui"));
	assert!(notices_md.contains("MIT License - Copyright Tokio Contributors"));
}

#[test]
fn cargo_self_scan_and_fold_deduplication_works() {
	let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
	let conf = Conf {
		r#in: Some(vec![manifest_dir.to_string_lossy().into_owned()]),
		cargo: Some(true),
		node: Some(false),
		silent: Some(true),
		..Conf::default()
	};
	let dirs = patterns_to_target_dirs(&conf);
	assert_eq!(dirs.len(), 1);

	let licenses = target_dirs_to_licenses(&dirs, &conf);
	assert!(
		licenses.iter().any(|d| d.name == "extrude-licenses" && d.version.starts_with("2.")),
		"expected self-scan to discover `extrude-licenses 2.x`"
	);
	assert!(
		licenses.iter().any(|d| d.name == "retrieve" && d.version.starts_with("2.")),
		"expected self-scan to discover `retrieve 2.x`"
	);
	assert!(
		licenses.iter().any(|d| d.name == "write-to-file" && d.version.starts_with("2.")),
		"expected self-scan to discover `write-to-file 2.x`"
	);

	// Fold duplicate entries manually
	let duped = fold_license_records([licenses[0].clone(), licenses[0].clone()]);
	assert_eq!(duped.len(), 1);
}

#[test]
fn yarn_v1_ndjson_table_parser_handles_progress_events_and_unknown_placeholders() {
	let ndjson = br#"{"type":"info","data":"yarn licenses v1.22.19"}
{"type":"table","data":{"head":["Name","Version","License","URL","VendorUrl","VendorName"],"body":[["lodash","4.17.21","MIT","https://lodash.com/","https://ihiroky.com","John-David Dalton"],["mystery","0.1.0","Unknown","Unknown","Unknown","Unknown"]]}}
"#;

	let parsed = parse_yarn_v1_licenses_json(ndjson, "legacy-web").unwrap();
	assert_eq!(parsed.len(), 2);
	assert_eq!(parsed[0].name, "lodash");
	assert_eq!(parsed[0].version, "4.17.21");
	assert_eq!(parsed[0].license, "MIT");
	assert_eq!(parsed[0].authors, "John-David Dalton <https://ihiroky.com>");
	assert_eq!(parsed[0].from, "legacy-web");

	assert_eq!(parsed[1].name, "mystery");
	assert_eq!(parsed[1].authors, "");
	assert_eq!(parsed[1].repository, "");
	assert_eq!(parsed[1].license, "");
}
