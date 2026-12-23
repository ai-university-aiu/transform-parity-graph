<h1 align="center">Transform Parity Graph</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/status-0.1.0%20built%3B%20cloud%20adapters%20untested-yellow?style=for-the-badge" alt="status 0.1.0 built, cloud adapters untested">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Draws one map of every place a machine learning pipeline changes data, and proves that duplicate transforms agree before a model is trained or promoted.</strong></p>

---

## What is Transform Parity Graph?

> Transform Parity Graph draws one map of every place a machine learning pipeline changes data, and proves that places doing the same job give the same answer, before a model is trained or promoted.

## Status: version 0.1.0 built and tested on one computer

Version **0.1.0** is built in Rust as one crate with a library and a command-line program.

The commands `build`, `check`, `diff`, `render`, `explain`, `schema`, and `waiver_audit` work on local files, **41 tests pass** in the default build and **43 with all features** (Chicago style, London style, property tests, and a 14-case conformance replay), and the code passes the English Readable Code checker with zero violations.

### What is NOT BUILT in 0.1.0

- Secret store adapters for the three clouds (credentials come only from each platform's standard search).
- A list operation on storage, the form `abfss://container/path` with the account from the environment, and private or sovereign cloud endpoints.
- The `serve` command and the REST interface (exit code 2 with a plain message).
- Every importer (tf.transform, SavedModel, ONNX, Airflow, Beam, scikit-learn, dbt, Spark).
- The `--fingerprints` input, Ed25519 graph signing, the counters export, and fuzzing.
- The thin libraries for Python, Java, JavaScript or TypeScript, Go, and C Sharp.

### Compatibility matrix

| Platform | Status |
|---|---|
| Open source software on your own machine | built and tested on one Linux computer only |
| Google Cloud Platform | storage adapter BUILT (`google_cloud`), translation tested against a simulated store only, real-cloud tests NOT RUN (untested) |
| Amazon Web Services | storage adapter BUILT (`amazon_web_services`), translation tested against a simulated store only, real-cloud tests NOT RUN (untested) |
| Microsoft Azure | storage adapter BUILT (`microsoft_azure`), translation tested against a simulated store only, real-cloud tests NOT RUN (untested) |

A platform is marked supported only after its tests pass on that platform, so no cloud is marked supported.

## Build

```bash
cargo build --release
cargo test
```

The program is `target/release/transform_parity_graph`.

### Optional cloud storage

Cloud locations are off by default, and the default build has no cloud dependency.

```bash
cargo build --release --features google_cloud          # gs://bucket/path
cargo build --release --features amazon_web_services   # s3://bucket/path
cargo build --release --features microsoft_azure       # abfss://container@account.dfs.core.windows.net/path
cargo build --release --all-features                   # all three
cargo test --all-features
```

With a feature on, any location setting accepts the matching form, for example:

```bash
transform_parity_graph build --manifest gs://my-bucket/manifests/pipeline.json --output s3://my-bucket/graphs/pipeline.json
transform_parity_graph check --graph abfss://lake@myaccount.dfs.core.windows.net/graphs/pipeline.json
```

Credentials come only from each platform's standard search (environment variables, credential files, an attached service identity), and the tool never logs or prints one.

An empty path, a trailing slash, or a dotted segment such as `..` is refused, and every storage failure exits with code 3 and a message that names the location.

Without the feature, a well-formed cloud location exits with code 3 and the message names the feature to turn on.

**Honest status:** these adapters were tested only against a simulated in-memory store, and never against a real Google Cloud, Amazon Web Services, or Microsoft Azure service.

## Use

```bash
# 1. Build the graph from a manifest (JSON or YAML)
transform_parity_graph build --manifest conformance/income_divisor_mismatch/manifest.json --output out/graph.json

# 2. Check it (exit 0 = parity verified, 1 = a finding that fails the check)
transform_parity_graph check --graph out/graph.json --strict \
  --report_output out/report.json --sarif_output out/report.sarif --dot_output out/graph.dot

# 3. Compare two graphs (exit 1 = regression)
transform_parity_graph diff --base out/clean.json --head out/graph.json

# 4. Other commands
transform_parity_graph render --graph out/graph.json --output out/graph.dot
transform_parity_graph explain --graph out/graph.json --finding_identifier <identifier from check>
transform_parity_graph waiver_audit --graph out/graph.json --within_days 30
transform_parity_graph schema --name check_report
```

Exit codes: 0 success, 1 a finding or failed gate, 2 configuration or schema error, 3 unreadable input or location, 4 internal error.

Add `--format json` to `build`, `check`, `render`, or `waiver_audit` for JSON on standard output, and `--format markdown|json|sarif` to `diff`.

Set `TRANSFORM_PARITY_GRAPH_NOW=2026-12-23T12:00:00Z` to pin the clock so that waiver results can be repeated exactly.

The committed manifests in `conformance/` show every scenario: a planted duplicate, a divisor mismatch, a difference within tolerance, an opaque node, valid and expired waivers, a comment waiver in YAML, an `exports_to` edge, a cycle, and a malformed manifest.

The five JSON schemas are in `schemas/` and are printed by `transform_parity_graph schema --name <name>`.

## Changelog

- **0.1.0, cloud storage adapters** (2026-12-23): optional adapters for `gs://`, `s3://`, and `abfss://` behind the feature flags `google_cloud`, `amazon_web_services`, and `microsoft_azure`, a location parser, a size check before download, 41 tests by default and 43 with all features. The version stays 0.1.0 because it is written into every conformance output.
- **0.1.0** (2026-12-23): first build. Core library, command-line program, five published JSON schemas, local storage, conformance suite, 37 tests.

## The documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v1.txt) | what the tool is, what it is not, and why it exists (the vision) |
| [Specification](docs/2_Specification_v1.txt) | the full product requirements |
| [Pseudocode](docs/3_Pseudocode_v3.txt) | every algorithm, written in English Readable Code |
| [Architecture](docs/4_Architecture_v1.txt) | the Rust design and the platform adapters |
| [Refinement](docs/5_Refinement_v3.txt) | what was measured and decided, and the gate checklist |
| [Completion](docs/6_Completion_v3.txt) | the honest status report |
| [Demonstration](docs/7_Demonstration_v3.txt) | the real commands that were run and their output |
| [Announcing paper](paper/transform_parity_graph_paper_v2.txt) | the scientific paper that announces version 0.1.0 and its optional cloud adapters |

## How it is built

- **Portable.** Runs on open source software with no cloud account, and on Google Cloud Platform, Amazon Web Services, and Microsoft Azure, with the open source path first.
- **Reachable from any language.** One Rust core, a JSON command-line interface, JSON schemas, a REST interface, and thin official libraries for Python, Java, JavaScript or TypeScript, Go, and C Sharp.
- **Independent.** This tool stands alone, with no shared library between it and the other five tools of the family.
- **Readable.** Names are whole English words, and code carries English Readable Code comments with a Purpose clause on every function, block, and line.

## The rules this repository follows

Read [CONSTITUTION.md](CONSTITUTION.md) for the full text: The Portability Commandment, The Language Reach Commandment, The English Readable Code Commandment, The Documentation-First Commandment, The Names-Not-Numbers Commandment, The Scientific Paper Commandment, The Whole-Word Commandment, and the Ratified Decisions.

## License

Apache-2.0. See [LICENSE](LICENSE).

---

<p align="center">Part of the <strong>AIU</strong> (Artificial Intelligence University) family of open standards and tools.</p>
