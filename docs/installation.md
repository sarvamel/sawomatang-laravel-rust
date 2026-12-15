# Installation

This page adds `sawomatang-laravel` to a Laravel for Rust application and proves the package
boots.

Package `sawomatang-laravel` `0.1.8`, commit `61f324b`, Rust `1.99`.

## Before you start

- Rust `1.99` or newer, edition 2024.
- `laravel-rust` `0.3.0` in the application.
- No external service and no package schema. The provider registers an empty migration
  directory.

## Add the dependency

From crates.io:

```toml
[dependencies]
sawomatang-laravel = "0.1"
```

From a sibling checkout:

```toml
[dependencies]
sawomatang-laravel = { path = "../sawomatang-laravel-rust" }
```

Import the crate as `sawomatang_laravel` (`Cargo.toml:22-23`). The crate features `sqlite`,
`postgres`, and `mysql` exist so the package can build, test, and publish on its own; the
application chooses its driver on its `laravel-rust` dependency (`Cargo.toml:48-51`).

## Register the provider

The provider is optional when the application only uses the conversion types. Register it when
the application runs package migrations:

```rust
use laravel::Application;
use sawomatang_laravel::SawomatangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SawomatangServiceProvider);
    })
    .create();
```

`SawomatangServiceProvider::register` adds `database/migrations` and calls `discover`
(`src/provider.rs:11`). The directory contains only `.gitkeep` at this version, so no table is
created.

## Run migrations

If the application already runs migrations, no extra command is needed for this package. A
`laravel migrate` run visits an empty migration directory.

## Verify

Run from the package root:

```sh
cargo test -p sawomatang-laravel --all-targets --features sqlite
cargo test -p sawomatang-laravel --doc --features sqlite
```

Expected: the unit tests and the two doctests in `src/lib.rs` pass. On `0.1.8` at commit
`61f324b` the first command reports 13 unit tests and 1 integration test, and the second
reports 2 doctests.

## If it fails

| Symptom | Cause | Fix |
| --- | --- | --- |
| `no matching package named laravel-rust` | The application has no `laravel-rust` dependency. | Add `laravel-rust = "0.3.0"`. |
| The application builds but migrations do not run | The provider is not registered. | Add `SawomatangServiceProvider` to the provider list. |
| A driver error at build time | No database feature is enabled on the application's `laravel-rust`. | Enable `database-sqlite`, `database-postgres`, or `database-mysql`. |
| `UnknownUnit` at runtime | The registry does not contain the code. | Use `UnitRegistry::standard()` or register the unit. |

## Next

Read [Usage](usage.md) for conversion, scaling, and custom units.

## Sources

- `Cargo.toml:3-5`, `Cargo.toml:48-51` — version, runtime, features.
- `src/lib.rs:7-28` — provider example and doctest.
- `src/provider.rs:11` — migration registration and discovery.
- `database/migrations/.gitkeep` — empty migration set.
- `justfile:4-6` — the same test commands.
