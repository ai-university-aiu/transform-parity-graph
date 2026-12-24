<h1 align="center">Transform Parity Graph</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/status-0.1.0%20built%3B%20cloud%20adapters%20emulator--tested%20only-yellow?style=for-the-badge" alt="status 0.1.0 built, cloud adapters tested against emulators only">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Draws one map of every place a machine learning pipeline changes data, and proves that duplicate transforms agree before a model is trained or promoted.</strong></p>

---

## What is Transform Parity Graph?

> Transform Parity Graph draws one map of every place a machine learning pipeline changes data, and proves that places doing the same job give the same answer, before a model is trained or promoted.

## Status: version 0.1.0 built and tested on one computer

Version **0.1.0** is built in Rust as one crate with a library and a command-line program.

The commands `build`, `check`, `diff`, `render`, `explain`, `schema`, and `waiver_audit` work on local files, **78 tests pass** in the default build and **86 with all features** (Chicago style, London style, property tests, and a 16-case conformance replay), and the code passes the English Readable Code checker with zero violations.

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
| Google Cloud Platform | storage adapter BUILT (`google_cloud`), reads tested against fake-gcs-server 1.56.1, and the adapter's write tested against Google's own storage-testbench (a small forwarder adds two reply headers the testbench omits; its XML-style delete, list, and resumable upload are not implemented, so those were not tested), real Google tests NOT RUN (untested) |
| Amazon Web Services | storage adapter BUILT (`amazon_web_services`), tested against the free open source emulator moto 5.2.7 (it does not check signatures), real-cloud tests NOT RUN (untested) |
| Microsoft Azure | storage adapter BUILT (`microsoft_azure`), tested against the free open source emulator Azurite 3.38.0 (blob endpoint only, no dfs endpoint), real-cloud tests NOT RUN (untested) |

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

**Honest status:** these adapters were tested against a simulated in-memory store and against three free open source emulators on one computer, and never against a real Google Cloud, Amazon Web Services, or Microsoft Azure service.

### Emulator tests

The emulator tests in `tests/emulator_storage.rs` run the real adapters against free open source look-alikes of the three storage services, and they skip with a printed note unless `EMULATOR_TESTS=1`, so `cargo test` stays hermetic.

| Platform | Emulator | Licence | Where to get it |
|---|---|---|---|
| Amazon S3 | moto 5.2.7 | Apache-2.0 | https://github.com/getmoto/moto (`pip install "moto[server]"`) |
| Google Cloud Storage | fake-gcs-server 1.56.1 | BSD-style (two conditions) | https://github.com/fsouza/fake-gcs-server |
| Google Cloud Storage (write path) | storage-testbench, commit 34353fb | Apache-2.0 | https://github.com/googleapis/storage-testbench |
| Azure Blob Storage | Azurite 3.38.0 | MIT | https://github.com/Azure/Azurite (`npm install azurite`) |

Start them on the local machine only, then run the tests:

```bash
moto_server -H 127.0.0.1 -p 5001 &
fake-gcs-server -scheme http -host 127.0.0.1 -port 4443 -backend memory -public-host 127.0.0.1:4443 &
azurite-blob --blobHost 127.0.0.1 --blobPort 10000 --silent &
EMULATOR_TESTS=1 cargo test --all-features --test emulator_storage
```

Google's storage-testbench is a Python program, and the tests that use it look for it at `GOOGLE_TESTBENCH_HOST` (default `127.0.0.1:9000`) and skip with a printed note if nothing answers there. To get and start it:

```bash
git clone https://github.com/googleapis/storage-testbench
cd storage-testbench
python3 -m venv venv
venv/bin/pip install -e .
PATH="$PWD/venv/bin:$PATH" venv/bin/python testbench_run.py 127.0.0.1 9000 10 &
```

The virtual environment's `bin` folder must be on `PATH` because the run script looks for `gunicorn` by name.

The adapters are pointed at the emulators with each platform's own variables: `AWS_ENDPOINT`, `AWS_ALLOW_HTTP`, and dummy keys for Amazon, `STORAGE_EMULATOR_HOST=127.0.0.1:4443` for Google, and `AZURE_STORAGE_USE_EMULATOR=true` for Azure, which uses Azurite's published development account and key.

**Safety note for `STORAGE_EMULATOR_HOST`:** this setting is for local test emulators only. When it is set, the Google adapter skips the real credential search, sends an empty credential and allows plain http to whatever address it names. Never set it in production, in a shared environment, or with real data, and point it only at a local address such as `127.0.0.1`. When it is absent or blank, nothing changes.

The test helper `tests/support/emulator_admin.py` needs `python3`, creates and deletes one bucket per run, and also holds the small forwarder that adds the `ETag` and `Last-Modified` reply headers the testbench omits and real Google sends. The testbench write test writes through the adapter, reads back through the adapter and the testbench's JSON interface, and runs `build` and `check` with every output written into the testbench.

Emulator limits: fake-gcs-server refuses the style of write the adapter sends, the testbench does not implement the XML-style delete, list, or resumable upload (so those adapter paths are untested) and omits two reply headers, so its write test uses the forwarder, real Google is not tested, moto and the two Google emulators do not check credentials or signatures, and Azurite has no dfs endpoint, so the abfss form is tested through the blob endpoint.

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

- **0.1.0, repeated JSON keys refused** (2026-12-23): a JSON graph file, or a line of a JSON Lines sample file, in which one object holds the same key twice is now refused with exit code two, naming the key with its line and column, instead of silently keeping the last value. Valid documents give the same output as before. 78 tests by default and 86 with all features, one new conformance case, no existing conformance output changed.
- **0.1.0, repeated YAML keys refused** (2026-12-23): a YAML or JSON manifest, configuration file, or waiver file in which the same key appears twice in one mapping is now refused with exit code two, naming the key, instead of silently keeping the last value. JSON graph files and sample lines were still read as JSON at that point (see the entry above). 56 tests by default and 63 with all features, one new conformance case, no existing conformance output changed.
- **0.1.0, shared feature name and YAML library** (2026-12-23): the shared Cargo feature that the three cloud features switch on is now named `cloud_storage` (it was `cloud_common`), and the YAML library is now `serde_yaml_ng` 0.10.0 in place of the unmaintained `serde_yaml`, with six new tests of the safe-parsing limits and no change to any conformance output. The emulator tests were not run for this change.
- **0.1.0, Google write tests** (2026-12-23): the Google adapter's write tested against Google's own storage-testbench through `GOOGLE_TESTBENCH_HOST`, and a fix so that the Google emulator mode never asks a real credential service. 48 tests with all features. No real cloud was used.
- **0.1.0, emulator tests** (2026-12-23): tests of the three cloud adapters against moto, fake-gcs-server, and Azurite, behind `EMULATOR_TESTS=1`, and a `STORAGE_EMULATOR_HOST` setting for the Google adapter. 46 tests with all features. No real cloud was used.
- **0.1.0, cloud storage adapters** (2026-12-23): optional adapters for `gs://`, `s3://`, and `abfss://` behind the feature flags `google_cloud`, `amazon_web_services`, and `microsoft_azure`, a location parser, a size check before download, 41 tests by default and 43 with all features. The version stays 0.1.0 because it is written into every conformance output.
- **0.1.0** (2026-12-23): first build. Core library, command-line program, five published JSON schemas, local storage, conformance suite, 37 tests.

## The documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v1.txt) | what the tool is, what it is not, and why it exists (the vision) |
| [Specification](docs/2_Specification_v1.txt) | the full product requirements |
| [Pseudocode](docs/3_Pseudocode_v3.txt) | every algorithm, written in English Readable Code |
| [Architecture](docs/4_Architecture_v2.txt) | the Rust design and the platform adapters |
| [Refinement](docs/5_Refinement_v6.txt) | what was measured and decided, and the gate checklist |
| [Completion](docs/6_Completion_v6.txt) | the honest status report |
| [Demonstration](docs/7_Demonstration_v5.txt) | the real commands that were run and their output |
| [Announcing paper](paper/transform_parity_graph_paper_v5.txt) | the scientific paper that announces version 0.1.0 and its optional cloud adapters, tested against local emulators |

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
