[![github]](https://github.com/usagi/fold-license)&ensp;[![crates-io]](https://crates.io/crates/fold-license)&ensp;[![docs-rs]](https://docs.rs/fold-license)&ensp;[![ci]](https://github.com/usagi/fold-license/actions/workflows/ci.yml)

[github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
[crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
[docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
[ci]: https://img.shields.io/github/actions/workflow/status/usagi/fold-license/ci.yml?style=for-the-badge&labelColor=555555&logo=githubactions&label=CI

[**English Documentation (README.md)**](README.md)

# `fold-license`

**複数のリポジトリ／ディレクトリから Rust (`Cargo.toml`) と Node.js (`package.json` / `node_modules`) の依存ライセンスを一括収集・重複畳み込み（fold）し、TOML・JSON・MessagePack で出力する CLI ＆ ライブラリ。**

`fold-license` は glob パターン（`-i "services/*" -i "apps/**"`）にマッチする複数のプロジェクトディレクトリを横断走査し、外部サードパーティプラグイン不要で依存パッケージのライセンス情報を回収します。同一 `(name, version)` の依存は 1 レコードに畳み込みつつ、どのプロジェクトから参照されたかを `from` フィールドへ集約し、**TOML (`[[licenses]]`)**・**JSON (`[...]`)**・**MessagePack** 形式で出力します。

---

## [`extrude-licenses`](https://crates.io/crates/extrude-licenses) との使い分け・連携

両クレートは共通のスキャンエンジン（`extrude-licenses v2.0+`）とデータスキーマを採用しており、用途に応じて単独でも組み合わせても使えます。

| ツール | 主な役割 | おすすめの用途 |
| :--- | :--- | :--- |
| **[`extrude-licenses`](https://crates.io/crates/extrude-licenses)** | **ライセンス文書レンダラ ＆ CI ポリシー監査ゲート** | 単一プロジェクトや JSON から `THIRD_PARTY_NOTICES.txt`・Markdown 表・HTML・CSV・Rust コード・カスタム `{{#each}}` テンプレートを生成したいとき、または `--deny-license` で CI 監査を行いたいとき。 |
| **`fold-license`**（本クレート） | **複数リポジトリ glob 一括集約 ＆ 構造化データパイプライン** | 多数のリポジトリを glob 横断（`-i "repos/*"`）して 1 つに畳み込みたいとき、別々の CI ジョブの成果物をマージ（`-m backend.msgpack -m web.json`）したいとき、設定ファイル駆動（`-c fold.toml`）や **TOML / MessagePack** で保存・配布したいとき。 |

### ワンライナー連携（`fold-license` → `extrude-licenses`）

進捗・診断ログはすべて `stderr` に出力されるため、`--silent` なしでもそのまま `stdout` をパイプできます：

```sh
fold-license -i "services/*" -i "apps/*" -f json --include-license-text \
  | extrude-licenses - --preset notices-md --deny-license "(?i)\bA?GPL\b" -o THIRD_PARTY_NOTICES.md
```

---

## `v2.0` の主な特徴

- **外部ライセンス取得プラグイン不要（標準環境だけで動作）**
  - **Rust (`--cargo`)**: 標準の `cargo metadata --format-version 1` を直接利用（`cargo-license` の事前インストール不要）。
  - **Node.js (`--node` / `--yarn`)**: `node_modules` を直接走査し、**npm・pnpm（`.pnpm` 仮想ストア対応）・yarn・bun** に標準対応（`node_modules` が未生成かつ `yarn.lock` がある場合のみ従来互換の `yarn licenses` フォールバックを試行）。
  - `--cargo` / `--node` のどちらも指定しない場合は、Rust と Node.js の**両方**を自動検出します。
- **複数 glob 横断 ＆ 参照元 (`from`) の自動畳み込み**
  - 複数のサブプロジェクトで共有されている `(name, version)` を自動統合し、片方に欠けているメタデータを補完しつつ `from` に `"api-server, billing-worker"` のように全参照元を記録します。
- **分散 CI スナップショットのマージ (`-m` / `--merge`)**
  - 別々の CI ランナーで出力した `.toml` / `.json` / `.msgpack` スナップショットを後から 1 つのデータセットへ畳み込めます。
- **TOML (`[[licenses]]`)・JSON (`[...]`)・名前付きマップ MessagePack 対応**
  - TOML 1.0/1.1 準拠の `[[licenses]]` テーブル出力、`extrude-licenses` や `jq` にそのまま渡せる JSON 配列、他言語（Python / Go / TypeScript `@msgpack/msgpack` 等）からもフィールド名で安全に読める自己記述型 MessagePack (`rmp_serde::to_vec_named`) を出力します。
- **設定ファイル (`-c conf.toml`) ＋ CLI 引数オーバーライド**
  - リポジトリにコミットした設定ファイルをベースに、出力先 `-o` やフォーマット `-f` だけを CLI 引数で上書きできます。

---

## インストール

```sh
cargo install fold-license
```

ライブラリとして利用する場合：

```toml
[dependencies]
fold-license = "2.0"
```

---

## 使い方（CLI）

```text
Usage: fold-license [OPTIONS]

Options:
  -c, --conf <CONF>            TOML 設定ファイルのパス (例: -c conf.toml)
  -f, --format <FORMAT>        出力フォーマット [json, toml, msgpack] (既定: toml)
  -i, --in <IN>                走査対象ディレクトリの glob パターン (省略時は `.`)
  -m, --merge <MERGE>          マージする既存スナップショットファイル (.json, .toml, .msgpack)
  -o, --out <OUT>              出力先ファイルパス (省略時は標準出力 stdout)
  -s, --silent                 stderr へのログ出力を抑制
  -p, --pretty                 テキスト出力 (toml / json) を整形して出力
      --cargo                  Rust (Cargo.toml) プロジェクトを走査
      --node                   Node.js (package.json / node_modules) プロジェクトを走査 [別名: --yarn]
      --include-license-text   LICENSE* / COPYING* / NOTICE* の全文を license_text に含める
      --include-dev            Cargo の [dev-dependencies] を含める
      --include-build          Cargo の [build-dependencies] を含める
      --include-root           ワークスペース自身のルートパッケージを含める
  -h, --help                   ヘルプを表示
  -V, --version                バージョンを表示
```

### 実行例

#### 1. モノレポ内の全 Rust ＆ Node.js プロジェクトを整形済み TOML に集約

```sh
fold-license -i "." -i "services/*" -i "frontend/*" -p -o target/licenses.toml
```

#### 2. 別々の CI ジョブで収集した成果物をマージ

```sh
# ジョブ1 (バックエンド):
fold-license -i "backend/*" --cargo -f msgpack -o backend.msgpack

# ジョブ2 (フロントエンド):
fold-license -i "web/*" --node -f json -o web.json

# リリース統合ジョブ:
fold-license -m backend.msgpack -m web.json -f json -p -o all-licenses.json
```

#### 3. 設定ファイル (`-c`) による実行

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

## ライセンス

- [MIT](LICENSE.md) © [USAGI.NETWORK / Usagi Ito](https://github.com/usagi/)
