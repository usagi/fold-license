[![github]](https://github.com/usagi/fold-license)&ensp;[![crates-io]](https://crates.io/crates/fold-license)&ensp;[![docs-rs]](https://docs.rs/fold-license)&ensp;[![ci]](https://github.com/usagi/fold-license/actions/workflows/ci.yml)

[github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
[crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
[docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
[ci]: https://img.shields.io/github/actions/workflow/status/usagi/fold-license/ci.yml?style=for-the-badge&labelColor=555555&logo=githubactions&label=CI

[**日本語ドキュメント (README.ja.md)**](README.ja.md)

# `fold-license`

**Multi-repository Cargo & Node.js dependency license aggregator ("folder") with TOML, JSON, and MessagePack output.**

`fold-license` traverses multiple project directories via glob patterns (`-i "services/*" -i "apps/**"`), collects Rust (`Cargo.toml`) and Node.js (`package.json` / `node_modules`) dependency metadata directly without external third-party plugins, deduplicates ("folds") shared `(name, version)` entries while recording every contributing project in `from`, and serializes the unified dataset to **TOML** (`[[licenses]]`), **JSON** (`[...]`), or **MessagePack**.

---

## Choosing Between `fold-license` and [`extrude-licenses`](https://crates.io/crates/extrude-licenses)

Both crates share the same scanning engine (`extrude-licenses` `v2.0+`) and schema, designed to complement each other cleanly:

| Tool | Primary Role | Best For |
| :--- | :--- | :--- |
| **[`extrude-licenses`](https://crates.io/crates/extrude-licenses)** | **Document Renderer & CI Policy Gate** | Scanning a project and generating `THIRD_PARTY_NOTICES.txt`, Markdown tables, standalone HTML, CSV, Rust source, custom `{{#each}}` templates, or failing CI on `--deny-license`. |
| **`fold-license`** (this crate) | **Multi-Repo Glob Aggregator & Binary/Config Data Pipeline** | Scanning dozens of globbed repositories (`-i "repos/*"`), merging snapshots across separate CI jobs (`-m backend.msgpack -m web.json`), config-file runs (`-c fold.toml`), and emitting **TOML / MessagePack / JSON** datasets. |

### 1-Line Multi-Repo Pipeline (`fold-license` → `extrude-licenses`)

Because diagnostic logs are written exclusively to `stderr`, you can pipe `fold-license` directly into `extrude-licenses`:

```sh
fold-license -i "services/*" -i "apps/*" -f json --include-license-text \
  | extrude-licenses - --preset notices-md --deny-license "(?i)\bA?GPL\b" -o THIRD_PARTY_NOTICES.md
```

---

## Key Features (`v2.0`)

- **Zero External License Plugins Required**:
  - **Rust (`--cargo`)**: Uses standard `cargo metadata --format-version 1` directly (`cargo-license` is no longer needed).
  - **Node.js (`--node` / `--yarn`)**: Walks `node_modules` directly across **npm, pnpm (`.pnpm` virtual store), yarn, and bun** (falling back to `yarn licenses` only if `node_modules` is absent and `yarn.lock` is present).
  - Auto-enables **both** Rust and Node.js scanning whenever neither `--cargo` nor `--node` is restricted.
- **Multi-Repo Glob Traversal & Smart Origin Folding**:
  - Pass any number of `-i <GLOB>` patterns; shared dependencies across sub-projects are folded by `(name, version)`, merging missing metadata and listing all contributing projects in `from` (e.g. `"api-server, billing-worker"`).
- **Distributed CI Snapshot Merging (`-m` / `--merge`)**:
  - Merge pre-generated `.toml`, `.json`, or `.msgpack` license snapshots produced on separate CI runners into a single unified dataset.
- **TOML (`[[licenses]]`), JSON (`[...]`), and Named-Map MessagePack**:
  - Valid TOML 1.0/1.1 table output (`[[licenses]]`), flat JSON arrays ready for `extrude-licenses` or `jq`, and self-describing MessagePack (`rmp_serde::to_vec_named`) interoperable with Rust, Python, Go, and TypeScript (`@msgpack/msgpack`).
- **TOML Configuration File + CLI Override (`-c` / `--conf`)**:
  - Commit a `fold-license.toml` config to your repository and override individual flags (`-o`, `-f`, `-p`, `-s`) on the command line.

---

## Installation

```sh
cargo install fold-license
```

To use as a Rust library:

```toml
[dependencies]
fold-license = "2.0"
```

---

## CLI Usage

```text
Usage: fold-license [OPTIONS]

Options:
  -c, --conf <CONF>            Path to a TOML configuration file (e.g. -c conf.toml)
  -f, --format <FORMAT>        Output serialization format [possible values: json, toml, msgpack]
  -i, --in <IN>                Input directory glob pattern(s) to scan (defaults to `.`)
  -m, --merge <MERGE>          Pre-existing license snapshot file(s) (.json, .toml, .msgpack) to fold
  -o, --out <OUT>              Write output to this file path instead of stdout
  -s, --silent                 Silence diagnostic log messages on stderr
  -p, --pretty                 Pretty-print text output (toml or json)
      --cargo                  Scan Rust (Cargo.toml) projects via cargo metadata
      --node                   Scan Node.js (package.json / node_modules) projects [aliases: yarn]
      --include-license-text   Embed full LICENSE* / COPYING* / NOTICE* texts into license_text
      --include-dev            Include Cargo [dev-dependencies] during project scans
      --include-build          Include Cargo [build-dependencies] during project scans
      --include-root           Include workspace root package(s) themselves in the output
  -h, --help                   Print help
  -V, --version                Print version
```

### Examples

#### 1. Fold all Rust & Node.js projects across a monorepo into pretty TOML

```sh
fold-license -i "." -i "services/*" -i "frontend/*" -p -o target/licenses.toml
```

#### 2. Merge separate CI build artifacts into compact MessagePack

```sh
# Job 1 (Linux Rust backend):
fold-license -i "backend/*" --cargo -f msgpack -o backend.msgpack

# Job 2 (Node.js frontend):
fold-license -i "web/*" --node -f json -o web.json

# Release Packaging Job:
fold-license -m backend.msgpack -m web.json -f json -p -o all-licenses.json
```

#### 3. Run via TOML Configuration File (`-c`)

```toml
# fold-license.toml (`fold-license -c fold-license.toml`)
format = "toml"
in = [".", "services/*", "apps/*"]
merge = ["vendor/prebuilt-licenses.json"]
out = "target/third-party-licenses.toml"
pretty = true
silent = false
cargo = true
node = true
include_license_text = false
```

---

## Library Usage

```rust
use fold_license::{
	Conf, Format, LicenseDatum,
	converter::{encode_licenses, fold_license_records, load_snapshot_bytes, patterns_to_target_dirs, target_dirs_to_licenses},
};

fn main() -> Result<(), fold_license::FoldError> {
	let conf = Conf {
		r#in: Some(vec![String::from(".")]),
		cargo: Some(true),
		node: Some(true),
		..Conf::default()
	};

	let dirs = patterns_to_target_dirs(&conf);
	let folded: Vec<LicenseDatum> = target_dirs_to_licenses(&dirs, &conf);

	// Round-trip via MessagePack, TOML, or JSON
	let msgpack = encode_licenses(&folded, Format::Msgpack, false)?;
	let restored = fold_license_records(load_snapshot_bytes(&msgpack, Some(Format::Msgpack))?);
	assert_eq!(folded, restored);
	Ok(())
}
```

---

## License

- [MIT](LICENSE.md) © [USAGI.NETWORK / Usagi Ito](https://github.com/usagi/)
