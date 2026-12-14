# Evidence

Scope: coverage, claims, drift, and probes behind the `sawomatang-laravel` docs and skill.
Version: `0.1.1` (`61f324b`), analyzed `2026-12-14`.

## 1. Coverage ledger

| Path | Lines | Role | Read | Evidence use |
| --- | --- | --- | --- | --- |
| `src/lib.rs` | 249 | public entry | full | re-exports, base constants, tests |
| `src/dimension.rs` | 44 | public source | full | dimensions and base units |
| `src/unit_code.rs` | 49 | public source | full | normalization and validation |
| `src/factor.rs` | 89 | public source | full | factors, rounding, division |
| `src/unit.rs` | 51 | public source | full | unit shape and tuple conversion |
| `src/quantity.rs` | 120 | public source | full | arithmetic, conversion, display |
| `src/registry.rs` | 100 | public source | full | standard units and lookup |
| `src/error.rs` | 75 | public source | full | error variants and messages |
| `src/provider.rs` | 15 | public source | full | migration registration |
| `tests/common/mod.rs` | 62 | test support | partial | provider wiring, driver switch |
| `tests/template.rs` | 8 | test | full | package boot test |
| `tests/database/migrations/0001_01_01_000000_create_users_table.rs` | 15 | test fixture | partial | users table used by the harness |
| `playground/src/app.rs` | 38 | example app | partial | provider wiring |
| `playground/src/main.rs` | 9 | example app | full | entry point |
| `Cargo.toml` | 65 | manifest | full | version, MSRV, features, dependencies |
| `CHANGELOG.md` | 12 | release notes | full | drift check |
| `justfile` | 76 | task runner | full | local equivalents of CI commands |
| `.github/workflows/ci.yml` | 164 | CI | full | gates and database jobs |
| `database/migrations/.gitkeep` | 0 | placeholder | full | proves the migration set is empty |
| `README.md` | 390 | docs | full | audit input |
| `docs/*.md` | 552 | docs | full | written in this pass |
| `.opencode/skills/sawomatang-laravel/**` | 628 | skill | full | written in this pass |

Summary: 11 tracked source files, 924 source lines in `src/`, `tests/`, and `playground/src/`,
all read; three support files were read partially because the docs do not depend on the rest of
their content. Generated and unrelated files (`Cargo.lock`, `.github/ISSUE_TEMPLATE/`,
`docker/`, `LICENSE.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`) were not used
as evidence.

## 2. Evidence table

| ID | Claim | Source | Anchor | Confidence | Notes |
| --- | --- | --- | --- | --- | --- |
| E-001 | `Dimension` has five variants and one base unit each. | public source | `src/dimension.rs:8-31` | CONFIRMED | `g`, `ml`, `pcs`, `s`, `mm` |
| E-002 | `UnitCode::new` trims, lowercases, and accepts 1–16 bytes of ASCII alphanumeric or `_`. | public source | `src/unit_code.rs:14-23` | CONFIRMED | test at `src/lib.rs:230-236` |
| E-003 | `Factor` requires a positive numerator and denominator. | public source | `src/factor.rs:17-22` | CONFIRMED | `Factor::one` is `1/1` |
| E-004 | `Rounding` has four modes and `HalfUp` is the default. | public source | `src/factor.rs:44-56` | CONFIRMED | `#[default]` |
| E-005 | Conversion multiplies by both factors and divides once. | public source | `src/quantity.rs:88-103` | CONFIRMED | `i128` intermediates |
| E-006 | `divide_rounded` rounds on magnitudes and checks `i64`. | public source | `src/factor.rs:58-89` | CONFIRMED | used by conversion and scale |
| E-007 | `500 mg` rounds to `1 g` under `HalfUp`/`Up` and `0 g` under `HalfEven`/`Down`. | test + probe | `src/lib.rs:132-191`, P-001 | CONFIRMED | negative case included |
| E-008 | `UnitRegistry::standard` has twelve units. | public source | `src/registry.rs:20-44` | CONFIRMED | five dimensions |
| E-009 | `register` rejects a duplicate code. | public source + probe | `src/registry.rs:47-55`, P-001 | CONFIRMED | test at `src/lib.rs:238-248` |
| E-010 | `factor_between` rejects mixed dimensions and returns the source-to-target factor. | public source | `src/registry.rs:80-99` | CONFIRMED | no reduction is applied |
| E-011 | `add` and `sub` require the same unit code. | public source | `src/quantity.rs:105-113` | CONFIRMED | `UnitMismatch` |
| E-012 | `Display` prints `{amount} {unit}`. | public source | `src/quantity.rs:116-119` | CONFIRMED | no thousands separator |
| E-013 | `InvalidScale` and `NegativeQuantity` have no trigger. | source search + probe | `src/error.rs:50-62` | CONFIRMED | `rg` finds only the declarations |
| E-014 | The provider registers an empty migration directory and calls `discover`. | public source | `src/provider.rs:4-14` | CONFIRMED | only `.gitkeep` |
| E-015 | Every API table row is marked `Since 0.1.0`. | changelog | `README.md#api`, `CHANGELOG.md:7-12` | WEAK | the changelog names the types, not each method |

Every public claim in `README.md`, `docs/`, and the skill maps to a row above. The `Since`
column is the only WEAK claim and is labelled as derived from the single release entry.

## 3. Drift table

| ID | Version | Documented | Observed | Guidance |
| --- | --- | --- | --- | --- |
| D-001 | `0.1.1` | `CHANGELOG.md` ends at `0.1.0` | `Cargo.toml:3` declares `0.1.1` | Treat the source at `61f324b` as the `0.1.1` contract; the drift is stated in README and `docs/compatibility.md`. |
| D-002 | `0.1.1` | No release tag for `0.1.1` in the checked-out history | `git log -1` is the merge commit `61f324b` | Cite the commit, not a tag, in every page header. |
| D-003 | `0.1.1` | `SawoError` advertises `InvalidScale` and `NegativeQuantity` | No source path constructs either variant | Document both as declared but unreachable; do not present them as recoverable states. |

## 4. Probe log

| ID | Command | Working directory | Runtime | Exit | Output | Date |
| --- | --- | --- | --- | --- | --- | --- |
| P-001 | `cargo test -p sawomatang-laravel --all-targets --features sqlite` | `/root/project/sawomatang-laravel-rust` | rustc 1.100.1 | 0 | 13 unit tests passed, 1 integration test passed | 2026-12-14 |
| P-002 | `cargo test -p sawomatang-laravel --doc --features sqlite` | `/root/project/sawomatang-laravel-rust` | rustc 1.100.1 | 0 | 2 doctests passed (`src/lib.rs:7`, `src/lib.rs:18`) | 2026-12-14 |

No PostgreSQL or MySQL probe was run: both need Docker services. The CI workflow defines those
jobs (`.github/workflows/ci.yml:55-120`), and this document does not claim a local pass for them.

## 5. Decision log

| Decision | Why | Alternative rejected |
| --- | --- | --- |
| Pin `0.1.1` at commit `61f324b` | Manifest version and checked-out HEAD agree; no `0.1.1` tag exists | Claiming a version range without a probe |
| Document the provider as optional | The value modules import no `laravel` type | Requiring a booted application for conversion |
| Document the two unused variants | They are public and a `match` must cover them | Pretending they are reachable |
| Mark the `Since` column WEAK | The changelog lists types once, not method-level history | Presenting inferred history as confirmed |
| Record no PostgreSQL/MySQL probe | No Docker service was started in this pass | Copying CI status as a local result |
