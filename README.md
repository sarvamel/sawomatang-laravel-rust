# sawomatang-laravel-rust

Package Laravel for Rust untuk satuan, dimensi, dan faktor konversi pada backend kafe `kedondongmasam`.

- Crate: `sawomatang-laravel`
- Provider: `SawoMatangServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p sawomatang-laravel --all-targets --features sqlite
cargo clippy -p sawomatang-laravel --all-targets --features sqlite -- -D warnings
```
