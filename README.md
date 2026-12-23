<h1 align="center">Transform Parity Graph</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/status-0.1.0%20built%20and%20tested%20locally-green?style=for-the-badge" alt="status 0.1.0 built and tested locally">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Draws one map of every place a machine learning pipeline changes data, and proves that duplicate transforms agree before a model is trained or promoted.</strong></p>

---

## What is Transform Parity Graph?

> Transform Parity Graph draws one map of every place a machine learning pipeline changes data, and proves that places doing the same job give the same answer, before a model is trained or promoted.

## Status: version 0.1.0 built and tested on one computer

Version **0.1.0** is built in Rust as one crate with a library and a command-line program.

The commands `build`, `check`, `diff`, `render`, `explain`, `schema`, and `waiver_audit` work on local files, **37 tests pass** (Chicago style, London style, property tests, and a 14-case conformance replay), and the code passes the English Readable Code checker with zero violations.

### What is NOT BUILT in 0.1.0

- Cloud storage and secret adapters for `gs://`, `s3://`, and `abfss://` (such locations are refused with exit code 3).
- The `serve` command and the REST interface (exit code 2 with a plain message).
- Every importer (tf.transform, SavedModel, ONNX, Airflow, Beam, scikit-learn, dbt, Spark).
- The `--fingerprints` input, Ed25519 graph signing, the counters export, and fuzzing.
- The thin libraries for Python, Java, JavaScript or TypeScript, Go, and C Sharp.

### Compatibility matrix

| Platform | Status |
|---|---|
| Open source software on your own machine | built and tested on one Linux computer only |
| Google Cloud Platform | untested, adapter NOT BUILT |
| Amazon Web Services | untested, adapter NOT BUILT |
| Microsoft Azure | untested, adapter NOT BUILT |

A platform is marked supported only after its tests pass on that platform.

## Build

```bash
cargo build --release
cargo test
```

The program is `target/release/transform_parity_graph`.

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

- **0.1.0** (2026-12-23): first build. Core library, command-line program, five published JSON schemas, local storage, conformance suite, 37 tests.

## The documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v1.txt) | what the tool is, what it is not, and why it exists (the vision) |
| [Specification](docs/2_Specification_v1.txt) | the full product requirements |
| [Pseudocode](docs/3_Pseudocode_v2.txt) | every algorithm, written in English Readable Code |
| [Architecture](docs/4_Architecture_v1.txt) | the Rust design and the platform adapters |
| [Refinement](docs/5_Refinement_v2.txt) | what was measured and decided, and the gate checklist |
| [Completion](docs/6_Completion_v2.txt) | the honest status report |
| [Demonstration](docs/7_Demonstration_v2.txt) | the real commands that were run and their output |
| [Announcing paper](paper/transform_parity_graph_paper_v1.txt) | the scientific paper that announces version 0.1.0 |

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
