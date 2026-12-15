# Introduction

`sawomatang-laravel` represents a measured amount as an integer quantity with a unit code and
converts it with exact rational factors. It is a Laravel for Rust package whose conversion
types do not depend on the framework.

Package `sawomatang-laravel` `0.1.8`, commit `61f324b`, Rust `1.99`, analyzed `2026-12-14`.

## Who this is for

Use the package when an application stores a measured value as an integer and must show or
compare it in another unit: a recipe in grams and kilograms, a pour in millilitres and litres,
a count in pieces, a duration in seconds and minutes, a length in millimetres and metres. The
reader is expected to know Rust and the
[`laravel-rust`](https://crates.io/crates/laravel-rust) `0.3.0` application builder.

## The model

- `Dimension`: `Mass`, `Volume`, `Count`, `Time`, or `Length`, each with one base unit
  (`src/dimension.rs:8`).
- `UnitCode`: a normalized code of 1 to 16 bytes (`src/unit_code.rs:10`).
- `Factor`: a positive rational number of base units per measured unit
  (`src/factor.rs:10`).
- `Unit`: a code, a dimension, and a factor to the dimension's base unit
  (`src/unit.rs:8`).
- `Quantity`: an `i64` amount and a `UnitCode` (`src/quantity.rs:10`).
- `UnitRegistry`: the units the application knows about (`src/registry.rs:8`).
- `Rounding`: `HalfUp`, `HalfEven`, `Down`, or `Up` (`src/factor.rs:46`).
- `SawoError`: the single error type (`src/error.rs:6`).

The conversion types import no `laravel` type. The only framework-facing file is
`SawomatangServiceProvider`, which registers an empty migration directory
(`src/provider.rs:7`).

## When not to use it

- The application needs currency conversion or money arithmetic; this package handles physical
  units, not currencies.
- The application needs compound or derived units such as `kg/m³`, speed, or pressure.
- The application needs to parse a unit from free-form text; only `UnitCode` normalization is
  provided.
- The application needs fractional amounts; quantities are `i64` counts in the chosen unit.

## First call

```rust
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let grams = Quantity::new(1_250, UnitCode::new("g").unwrap());
let kilograms = grams
    .convert_to(&registry, &UnitCode::new("kg").unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(kilograms.amount(), 1);
assert_eq!(kilograms.unit().as_str(), "kg");
```

See [Installation](installation.md) for the dependency and provider setup, and
[Usage](usage.md) for conversion, scaling, registry, and error recipes.

## Sources

- `src/lib.rs:39-60` — re-exports and the `base` constants.
- `src/dimension.rs:8-31` — dimensions and base units.
- `src/unit_code.rs:14-23` — code normalization and validation.
- `src/factor.rs:10-22`, `src/factor.rs:46` — factor and rounding.
- `src/quantity.rs:10`, `src/quantity.rs:88-103` — quantity and conversion.
- `src/registry.rs:20-44` — the standard registry.
- `src/error.rs:6` — the error enum.
- `src/provider.rs:7` — the service provider.
