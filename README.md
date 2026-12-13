# EnvGuard

Validate before you deploy.

A small local Rust CLI for checking dotenv configuration against a TOML schema or an example file. No service, account, or network access is required by the CLI.

**Status:** source implementation on main; registry or binary release not implied.

## Architecture

**Runtime:** Local Rust executable.

clap command parsing → dotenv parser → TOML schema loading → validator → terminal or JSON report. `src/parser.rs` handles dotenv syntax, `src/config.rs` loads rules, `src/validator.rs` checks values; `src/main.rs` handles CLI I/O. No background service or network requests.

## Capabilities

Validate variables before deployments, compare environment names across environments, generate a schema from an example file, and enforce validation in CI.

## Get started

```sh
git clone https://github.com/mtcxdev/envguard.git
cd envguard
cargo install --path .
envguard --help
```

## Installation from source

Install stable Rust and Cargo, then run `cargo install --path .` from this repository. Registry distribution is not available yet.

## Usage

```sh
envguard check
envguard check --file .env.production --schema envguard.toml
envguard check --example .env.example --strict
envguard check --json
envguard init --from .env.example
envguard diff .env.local .env.production
```

By default, check reads .env and envguard.toml. Example mode requires each example variable to be present and nonblank, without comparing actual values. Unknown variables are warnings unless strict mode is enabled.

## Rules

```toml
[variables.PORT]
type = "integer"
min = 1
max = 65535

[variables.APP_ENV]
allowed = ["development", "staging", "production"]

[variables.API_KEY]
required = true
min_length = 1
```

Supported types: string, integer (signed 64-bit), boolean (true/false), URL (absolute with host). Required defaults to true. Optional missing variables are skipped; optional present values still undergo validation. Duplicate names are errors.

## Exit codes

- 0: success or matching names
- 1: failed validation or different variable names
- 2: file, schema, or command error

## Security and limits

EnvGuard does not print configuration values or execute shell code. Generated schemas contain names only. Reports do include variable names; do not embed secrets in names. Use dummy values in examples. The parser supports single-line literal dotenv assignments, optional export, quotes and comments; it intentionally does not expand variables or support multiline values. The init command never overwrites an existing file. JSON mode returns a JSON report for completed validation; input errors go to stderr. This is a configuration validator, not a secret scanner or vault.

## Development

```sh
cargo test
cargo clippy --all-targets
cargo fmt --check
```

MIT licensed.

## Support development

This project is MIT licensed. All implemented functionality is available without a donation, paid tier or license check. If it helps you, consider [sponsoring mtcxdev on GitHub](https://github.com/sponsors/mtcxdev) to support maintenance, documentation and future improvements. Sponsorship is entirely optional.
