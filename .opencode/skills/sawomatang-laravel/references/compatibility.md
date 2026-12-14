# Compatibility

Scope: versions, features, and drivers for `sawomatang-laravel`. Version: `0.1.1` (`61f324b`).
Mirrors: `docs/compatibility.md`.

## Supported

| Item | Range | Evidence |
| --- | --- | --- |
| Rust | `1.99` or newer | `Cargo.toml:5` `rust-version` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | `0.3.0` | `Cargo.toml:42` |
| SQLite | `sqlite` feature | `justfile:4-6` test command |
| PostgreSQL | `postgres` feature | `justfile:13-15` |
| MySQL | `mysql` feature | `justfile:18-20` |

## Features

| Feature | Effect | When to enable |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Standalone build, local tests, docs.rs |
| `postgres` | `laravel-rust/database-postgres` | Standalone build against PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | Standalone build against MySQL |

An application normally does not enable these on `sawomatang-laravel`; it selects the driver
on its own `laravel-rust` dependency (`Cargo.toml:48-51`).

## Database

No table is owned. The provider registers `database/migrations`, which contains only
`.gitkeep` (`src/provider.rs:11`). A migration run visits an empty directory.

## Version notes

- The crate version is `0.1.1`; `CHANGELOG.md` records `0.1.0` only. No public API change is
  documented between the two, and the source at `61f324b` exposes the surface in
  [api.md](api.md).
- No deprecation is declared in the source or changelog.
- `InvalidScale` and `NegativeQuantity` are declared but unreachable at `0.1.1`
  (`src/error.rs:50-62`).

## Sources

- `Cargo.toml:3-5`, `Cargo.toml:42`, `Cargo.toml:48-51` — version, MSRV, edition, features.
- `CHANGELOG.md` — release entries.
- `justfile:4-20` — test and database commands.
- `src/provider.rs:11` — migration registration.
- `src/error.rs:50-62` — unused variants.
