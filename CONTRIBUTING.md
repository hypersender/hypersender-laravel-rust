# Contributing

Thank you for your interest in contributing to Hypersender for Laravel Rust.

## Reporting issues

Open an issue on GitHub with a clear title, steps to reproduce, expected and actual behavior, and your `rustc --version`, `laravel-rust` version and package version.

## Pull requests

1. Fork the repository and create a branch.
2. Make your change and add a test in `tests/package.rs`.
3. Make sure the checks pass:

   ```bash
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

4. Open a pull request describing the change.

The package follows the [Laravel Rust package guide](https://laravel.com/rust/docs/packages): `laravel-rust` with default features off, and HTTP calls through `laravel::http::client` so `client::fake()` works in tests.
