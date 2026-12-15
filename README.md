# sawomatang-laravel

`sawomatang-laravel` is a Laravel for Rust crate that represents measured amounts as
integer quantities with a unit code and converts them with exact rational factors. The crate
name is `sawomatang-laravel`; the library name is `sawomatang_laravel`.

## Status

| Field | Value |
| --- | --- |
| Version | `0.1.8` (`Cargo.toml:3`) |
| Runtime | Rust 1.99 or newer, edition 2024 (`Cargo.toml:4-5`) |
| Maintenance | Unknown; the repository states no policy. Latest release is `0.1.8`. |
| License | MIT (`Cargo.toml:7`, `LICENSE.md:1`) |

## What it is

The crate owns a small, framework-independent model for measured values:

- `Dimension` — `Mass`, `Volume`, `Count`, `Time`, or `Length`, each with one base unit.
- `UnitCode` — a normalized unit identifier such as `g`, `kg`, `ml`, or `pcs`, limited to
  1–16 bytes of ASCII letters, digits, and underscores (`src/unit_code.rs:14-23`).
- `Factor` — the positive rational number of base units in one measured unit, stored as an
  `i64` numerator and denominator (`src/factor.rs:9-22`).
- `Unit` — a code, its dimension, and its factor to the dimension's base unit
  (`src/unit.rs:7-22`).
- `Quantity` — an `i64` amount and a `UnitCode` (`src/quantity.rs:9-19`).
- `UnitRegistry` — the set of units an application knows about
  (`src/registry.rs:7-44`).
- `Rounding` — `HalfUp`, `HalfEven`, `Down`, or `Up`, applied once at the end of a
  conversion or scale (`src/factor.rs:44-56`, `src/quantity.rs:88-103`).

The crate also exports `SawomatangServiceProvider`, `SawoError`, `SawoResult`, and the
`base` module with the five base unit codes (`src/lib.rs:39-60`). All arithmetic uses
`i128` intermediates and returns an `i64` result; no operation uses `f64`.

## What it is for

The crate converts a measured amount between units that share a dimension, and it refuses
operations that mix dimensions or units. It fits code that stores integer amounts — a
recipe, a stock count, a delivery weight — and needs the same value in another unit without
floating-point drift:

- `2 kg` becomes `2_000 g` and `3 l` becomes `3_000 ml` (`src/lib.rs:70-98`).
- `1_250 g` becomes `1 kg` when rounding half up (`src/lib.rs:18-28`).
- `500 mg` rounds to `1 g` with `HalfUp`, `0 g` with `HalfEven` or `Down`, and `1 g` with
  `Up` (`src/lib.rs:132-191`).
- `10 g` converted to `ml` fails with `SawoError::DimensionMismatch`.
- `1 kg + 1 g` fails with `SawoError::UnitMismatch` (`src/lib.rs:109-116`).

The crate does not read configuration, persist anything, or serve requests. The service
provider registers the package migration directory and runs framework discovery
(`src/provider.rs:9-15`); the directory contains no migration at this version, so provider
registration creates no table.

## Requirements

- Rust 1.99 or newer; edition 2024 (`Cargo.toml:4-5`).
- `laravel-rust` `0.3.0`: the crate depends on it with the `database` feature
  (`Cargo.toml:42`).
- No database driver is required for the unit primitives. Registering the provider does not
  select a driver either; the application enables `database-sqlite`, `database-postgres`,
  or `database-mysql` on its own `laravel-rust` dependency (`docs/installation.md`).
- No external service, network access, environment variable, or database table is used by
  the primitives (`src/lib.rs`, `src/quantity.rs`, `src/registry.rs`).

## Install

```toml
[dependencies]
sawomatang-laravel = "0.1"
```

Or:

```sh
cargo add sawomatang-laravel
```

Import the library as `sawomatang_laravel` (`Cargo.toml:22-23`).

## Quick start

This program builds the standard registry, converts `1_250 g` to kilograms with half-up
rounding, and prints the result. It is the same conversion the crate's doc test executes
(`src/lib.rs:18-28`).

```rust
use sawomatang_laravel::{Quantity, Rounding, SawoError, UnitCode, UnitRegistry};

fn main() -> Result<(), SawoError> {
    let registry = UnitRegistry::standard();
    let grams = Quantity::new(1_250, UnitCode::new("g")?);
    let kilograms = grams.convert_to(&registry, &UnitCode::new("kg")?, Rounding::HalfUp)?;

    println!("{kilograms}");
    assert_eq!(kilograms.amount(), 1);
    Ok(())
}
```

Expected output:

```text
1 kg
```

Verify the underlying behavior with the crate's own tests:

```sh
cargo test -p sawomatang-laravel --doc --features sqlite
```

`UnitRegistry::standard()` registers twelve units: `mg`, `g`, `kg`, `ml`, `l`, `pcs`, `s`,
`min`, `h`, `mm`, `cm`, and `m` (`src/registry.rs:18-44`).

## Core concepts

### Dimension and base unit

`Dimension` has five variants. Each has exactly one base unit: `g` for mass, `ml` for volume,
`pcs` for count, `s` for time, and `mm` for length (`src/dimension.rs:21-32`). Only units
with the same dimension convert into each other.

### Factor

`Factor` is the number of base units in one measured unit. `kg` is `1000/1`, `mg` is
`1/1000`, and `min` is `60/1` (`src/factor.rs:5-13`, `src/registry.rs:22-35`). Both parts
must be positive; `Factor::new` rejects zero and negative values with
`SawoError::InvalidFactor` (`src/factor.rs:17-22`).

### Rounding once

A conversion multiplies the amount by the source factor and the target factor, then divides
once and rounds once (`src/quantity.rs:88-103`). This avoids compounding rounding error
across intermediate units. `Rounding::default()` is `HalfUp` (`src/factor.rs:44-49`).

### Registry

A `UnitRegistry` is a `Vec<Unit>` with lookups by code. `UnitRegistry::empty()` starts with
nothing; `UnitRegistry::standard()` adds the twelve built-in units. `register` rejects a
duplicate code with `SawoError::DuplicateUnit` (`src/registry.rs:46-55`).

## Usage

All examples below are complete programs or functions. The expected values come from the
crate's unit tests and doc tests, which run with `cargo test -p sawomatang-laravel
--all-targets --features sqlite` and `cargo test -p sawomatang-laravel --doc --features
sqlite`.

### Convert a quantity to another unit

Conversion uses the source and target factors and rounds once at the end.

```rust
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let litres = Quantity::new(3, UnitCode::new("l").unwrap());
let millilitres = litres
    .convert_to(&registry, &UnitCode::new("ml").unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(millilitres.amount(), 3_000);
assert_eq!(millilitres.unit().as_str(), "ml");
```

Verification: the assertion passes; the same conversion is tested at `src/lib.rs:91-98`.
A conversion between different dimensions returns `SawoError::DimensionMismatch`
(`src/quantity.rs:88-94`), and an unregistered target returns `SawoError::UnknownUnit`.

### Convert to the base unit and scale by a factor

`to_base` always converts to the dimension's base unit with `Rounding::HalfUp`.
`scale` multiplies the amount by a `Factor` and keeps the unit unchanged.

```rust
use sawomatang_laravel::{Factor, Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let recipe = Quantity::new(2, UnitCode::new("kg").unwrap());
assert_eq!(recipe.to_base(&registry).unwrap(), 2_000);

let fifteen_percent_up = Quantity::new(150, UnitCode::new("ml").unwrap())
    .scale(Factor::new(105, 100).unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(fifteen_percent_up.amount(), 158);
```

Verification: the assertions pass; `to_base` is tested at `src/lib.rs:222-228` and `scale`
at `src/lib.rs:118-130`.

### Add and subtract quantities in the same unit

`add` and `sub` require equal `UnitCode` values. The result keeps the left unit.

```rust
use sawomatang_laravel::{Quantity, UnitCode};

let one_kilogram = Quantity::new(1, UnitCode::new("kg").unwrap());
let two_kilograms = one_kilogram
    .add(&Quantity::new(1, UnitCode::new("kg").unwrap()))
    .unwrap();

assert_eq!(two_kilograms.amount(), 2);

let error = Quantity::new(1, UnitCode::new("kg").unwrap())
    .add(&Quantity::new(1, UnitCode::new("g").unwrap()))
    .unwrap_err();

assert!(matches!(error, sawomatang_laravel::SawoError::UnitMismatch { .. }));
```

Verification: the assertions pass; mismatched units are tested at `src/lib.rs:109-116`.

### Register a custom unit and read the factor between units

`Unit::try_from` validates the code and factor. Registering a duplicate code fails.
`factor_between` returns the factor that turns the first code into the second.

```rust
use sawomatang_laravel::{Dimension, Factor, SawoError, Unit, UnitCode, UnitRegistry};

let mut registry = UnitRegistry::standard();
let dozen = Unit::try_from(("dozen", Dimension::Count, 12, 1)).unwrap();
registry.register(dozen).unwrap();

let factor = registry
    .factor_between(&UnitCode::new("dozen").unwrap(), &UnitCode::new("pcs").unwrap())
    .unwrap();

assert_eq!(factor.numerator(), 12);
assert_eq!(factor.denominator(), 1);

let duplicate = Unit::try_from(("dozen", Dimension::Count, 12, 1)).unwrap();
assert!(matches!(
    registry.register(duplicate).unwrap_err(),
    SawoError::DuplicateUnit { .. }
));
```

Verification: the assertions pass; duplicate registration is tested at `src/lib.rs:238-248`.

### Register the service provider

The provider registers the package migration directory and calls framework discovery.
There are no package tables at `0.1.8`, so registration changes no schema.

```rust
use laravel::Application;
use sawomatang_laravel::SawomatangServiceProvider;

let _app = Application::configure()
    .with_providers(|providers| {
        providers.add(SawomatangServiceProvider);
    })
    .create();
```

Verification: the crate's doc test compiles this example with `cargo test -p
sawomatang-laravel --doc --features sqlite` (`src/lib.rs:7-16`).

## API

### Types and constructors

| Name | Kind | Signature or shape | Required | Result | Failures | Since |
| --- | --- | --- | --- | --- | --- | --- |
| `Dimension` | enum | `Mass`, `Volume`, `Count`, `Time`, `Length` | yes | — | — | `0.1.0` |
| `Dimension::base_unit` | method | `fn base_unit(self) -> &'static str` | yes | base code | — | `0.1.0` |
| `UnitCode::new` | function | `fn new(code: impl Into<String>) -> Result<Self, SawoError>` | yes | normalized code | `InvalidUnitCode` | `0.1.0` |
| `UnitCode::as_str` | method | `fn as_str(&self) -> &str` | yes | code | — | `0.1.0` |
| `Factor::new` | function | `fn new(numerator: i64, denominator: i64) -> Result<Self, SawoError>` | yes | factor | `InvalidFactor` | `0.1.0` |
| `Factor::one` | function | `fn one() -> Self` | yes | `1/1` | — | `0.1.0` |
| `Factor::numerator` | method | `fn numerator(self) -> i64` | yes | numerator | — | `0.1.0` |
| `Factor::denominator` | method | `fn denominator(self) -> i64` | yes | denominator | — | `0.1.0` |
| `Rounding` | enum | `HalfUp`, `HalfEven`, `Down`, `Up` | yes | — | — | `0.1.0` |
| `Unit::new` | function | `fn new(code: UnitCode, dimension: Dimension, factor: Factor) -> Self` | yes | unit | — | `0.1.0` |
| `Unit::code` | method | `fn code(&self) -> &UnitCode` | yes | code | — | `0.1.0` |
| `Unit::dimension` | method | `fn dimension(&self) -> Dimension` | yes | dimension | — | `0.1.0` |
| `Unit::factor` | method | `fn factor(&self) -> Factor` | yes | factor | — | `0.1.0` |
| `Unit` | trait impl | `TryFrom<(&str, Dimension, i64, i64)>` | yes | unit | `InvalidUnitCode`, `InvalidFactor` | `0.1.0` |
| `Quantity::new` | function | `fn new(amount: i64, unit: UnitCode) -> Self` | yes | quantity | — | `0.1.0` |
| `Quantity::amount` | method | `fn amount(&self) -> i64` | yes | amount | — | `0.1.0` |
| `Quantity::unit` | method | `fn unit(&self) -> &UnitCode` | yes | unit | — | `0.1.0` |
| `Quantity::is_zero` | method | `fn is_zero(&self) -> bool` | yes | flag | — | `0.1.0` |
| `UnitRegistry::empty` | function | `fn empty() -> Self` | yes | empty registry | — | `0.1.0` |
| `UnitRegistry::standard` | function | `fn standard() -> Self` | yes | twelve units | — | `0.1.0` |
| `UnitRegistry::register` | method | `fn register(&mut self, unit: Unit) -> Result<(), SawoError>` | yes | — | `DuplicateUnit` | `0.1.0` |
| `UnitRegistry::unit` | method | `fn unit(&self, code: &UnitCode) -> Option<&Unit>` | yes | lookup | — | `0.1.0` |
| `UnitRegistry::require` | method | `fn require(&self, code: &UnitCode) -> Result<&Unit, SawoError>` | yes | lookup | `UnknownUnit` | `0.1.0` |
| `UnitRegistry::units` | method | `fn units(&self) -> &[Unit]` | yes | slice | — | `0.1.0` |
| `SawomatangServiceProvider` | unit struct | registers migrations and discovery | no | — | — | `0.1.0` |
| `SawoError` | enum | ten variants | yes | — | — | `0.1.0` |
| `SawoResult<T>` | type alias | `Result<T, SawoError>` | yes | — | — | `0.1.0` |
| `base` | module | `MASS`, `VOLUME`, `COUNT`, `TIME`, `LENGTH` | no | `&str` | — | `0.1.0` |

### Operations

| Name | Signature | Returns | Failures | Since |
| --- | --- | --- | --- | --- |
| `Quantity::add` | `fn add(&self, other: &Quantity) -> Result<Quantity, SawoError>` | sum in `self` unit | `UnitMismatch`, `Overflow` | `0.1.0` |
| `Quantity::sub` | `fn sub(&self, other: &Quantity) -> Result<Quantity, SawoError>` | difference in `self` unit | `UnitMismatch`, `Overflow` | `0.1.0` |
| `Quantity::scale` | `fn scale(&self, factor: Factor, rounding: Rounding) -> Result<Quantity, SawoError>` | scaled quantity in `self` unit | `Overflow` | `0.1.0` |
| `Quantity::to_base` | `fn to_base(&self, registry: &UnitRegistry) -> Result<i64, SawoError>` | base-unit amount, `HalfUp` | `UnknownUnit`, `Overflow` | `0.1.0` |
| `Quantity::convert_to` | `fn convert_to(&self, registry: &UnitRegistry, target: &UnitCode, rounding: Rounding) -> Result<Quantity, SawoError>` | quantity in target unit | `UnknownUnit`, `DimensionMismatch`, `Overflow` | `0.1.0` |
| `Quantity::convert_to_unit` | `fn convert_to_unit(&self, registry: &UnitRegistry, target: &Unit, rounding: Rounding) -> Result<Quantity, SawoError>` | quantity in target unit | `UnknownUnit`, `DimensionMismatch`, `Overflow` | `0.1.0` |
| `UnitRegistry::convert` | `fn convert(&self, quantity: &Quantity, target: &UnitCode, rounding: Rounding) -> Result<Quantity, SawoError>` | delegates to `Quantity::convert_to` | same as `convert_to` | `0.1.0` |
| `UnitRegistry::factor_between` | `fn factor_between(&self, from: &UnitCode, to: &UnitCode) -> Result<Factor, SawoError>` | factor `from → to` | `UnknownUnit`, `DimensionMismatch`, `Overflow` | `0.1.0` |

`Quantity`, `Unit`, `Factor`, `UnitCode`, `Dimension`, and `Rounding` implement
`serde::Serialize` and `serde::Deserialize`. `UnitCode` serializes as a string and validates
when it deserializes; `Dimension` and `Rounding` use snake_case names
(`src/unit_code.rs:8-10`, `src/dimension.rs:6-7`, `src/factor.rs:44-46`).

## Errors

`SawoError` derives `thiserror::Error` and is not `#[non_exhaustive]`; a caller may match
every variant. There is no HTTP status mapping in the crate (`src/error.rs:4-69`).

| Error | Cause | Retryable | Recovery |
| --- | --- | --- | --- |
| `InvalidUnitCode { code }` | Code is empty, longer than 16 bytes, or has a character other than ASCII alphanumeric or `_` after trimming and lowercasing | no | Pass a code that passes `UnitCode::new` |
| `UnknownUnit { code }` | The registry has no unit with that code | no | Register the unit or fix the code |
| `DuplicateUnit { code }` | A unit with that code is already registered | no | Use the existing unit; do not register twice |
| `DimensionMismatch { from, to }` | A conversion targets a different dimension | no | Convert to a unit of the same dimension |
| `UnitMismatch { left, right }` | `add` or `sub` receives a different unit code | no | Convert one side first, then operate |
| `InvalidFactor { numerator, denominator }` | A factor part is zero or negative | no | Pass positive `i64` values |
| `InvalidScale { numerator, denominator }` | Defined in the enum but not returned by any operation at `0.1.8` | — | Match it for exhaustiveness; do not expect it |
| `NegativeQuantity { amount }` | Defined in the enum but not returned by any operation at `0.1.8` | — | Match it for exhaustiveness; do not expect it |
| `Overflow` | An `i128` intermediate or the `i64` result does not fit | no | Use smaller amounts or factors |
| `Database(laravel::Error)` | A framework error converted with `From<laravel::Error>` | depends on the framework error | Handle the wrapped framework error |

The `Display` text comes from `#[error(...)]` attributes in `src/error.rs:8-68`. Treat it as
diagnostic text, not a stable machine contract.

## Limits

- A unit code is 1–16 bytes after `trim()` and ASCII lowercasing; allowed bytes are ASCII
  letters, digits, and `_` (`src/unit_code.rs:14-23`).
- `Factor` parts are positive `i64` values; zero and negative values are rejected
  (`src/factor.rs:17-22`).
- A quantity amount is an `i64`; conversion and scaling use `i128` intermediates and return
  `SawoError::Overflow` when the result does not fit an `i64` (`src/factor.rs:58-89`).
- `to_base` always uses `Rounding::HalfUp`; the other operations take the rounding mode from
  the caller (`src/quantity.rs:59-63`).
- The standard registry has twelve units in five dimensions (`src/registry.rs:20-44`).
- The crate holds no state between calls; a `UnitRegistry` is an in-memory `Vec<Unit>` and
  is not persisted (`src/registry.rs:7-10`).
- The package migration directory is empty at `0.1.8`; no table is created
  (`database/migrations/.gitkeep`).

## Compatibility

| Consumer | Supported | Tested | Notes |
| --- | --- | --- | --- |
| Rust | `1.99` or newer | `1.99.0` in the MSRV CI job; `1.100.1` for this analysis | Edition 2024 |
| `laravel-rust` | `0.3.0` (caret) | CI resolves `0.3.x` | The crate enables `database` |
| SQLite | crate feature `sqlite` | CI test job | Feature only lets the crate build standalone; the application still owns the driver |
| PostgreSQL | crate feature `postgres` | CI test job | Same |
| MySQL | crate feature `mysql` | CI test job | Same |

The crate features exist so the crate can build and publish on its own; an application
enables its driver on its own `laravel-rust` dependency (`Cargo.toml:46-51`).

## Non-goals

- No floating-point arithmetic. Amounts and factors are integers.
- No unit parsing from free-form text; only `UnitCode` normalization and validation.
- No compound or derived units, dimensional algebra, or conversion of rates.
- No currency, money, or locale-specific formatting.
- No persistence, table, HTTP route, console command, schedule, queue job, or configuration
  key.
- No automatic selection of a database driver.
- No guarantee about display text stability.

## Documentation

- `docs/introduction.md` — model, when to use, when not to use.
- `docs/installation.md` — dependency, provider, migrations, driver.
- `docs/usage.md` — task recipes.
- `docs/architecture.md` — module layout, lifecycle, invariants.
- `docs/errors.md` — every error variant.
- `docs/compatibility.md` — versions, drivers, features.
- `.opencode/skills/sawomatang-laravel/SKILL.md` — usage skill for agents.

## License

MIT (`LICENSE.md:1`).
