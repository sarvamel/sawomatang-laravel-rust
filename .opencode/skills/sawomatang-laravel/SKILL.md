---
name: sawomatang-laravel
description: Use when adding unit-aware measured amounts to a Laravel for Rust application with sawomatang-laravel 0.1.1: convert grams, kilograms, millilitres, litres, pieces, seconds, minutes, hours, millimetres, centimetres, and metres with exact rational factors and explicit rounding, or register a custom unit.
---

# sawomatang-laravel usage

Package `sawomatang-laravel` `0.1.1` (commit `61f324b`), Rust `1.99`, analyzed `2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application stores a measured amount as an
integer and must convert it between units of one dimension. The package supplies `Dimension`,
`UnitCode`, `Factor`, `Unit`, `Quantity`, `UnitRegistry`, `Rounding`, and `SawoError`.

Do not use it for currencies, compound units, free-form unit parsing, or fractional amounts.
Those are outside the package.

## 2. Fast path

1. Install `sawomatang-laravel = "0.1"` and keep `laravel-rust = "0.3.0"` in the application.
2. Build `UnitRegistry::standard()` once for the common cafe units, or `UnitRegistry::empty()`
   plus `Unit::try_from` and `register` for custom units (`src/registry.rs:20-44`).
3. Build `Quantity::new(amount, UnitCode::new("g")?)` from an integer amount
   (`src/quantity.rs:17`).
4. Convert with an explicit `Rounding` and check the result
   (`src/quantity.rs:66-103`).
5. Verify with `cargo test -p sawomatang-laravel --all-targets --features sqlite`.

```rust
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let grams = Quantity::new(1_250, UnitCode::new("g").unwrap());
let kilograms = grams
    .convert_to(&registry, &UnitCode::new("kg").unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(kilograms.amount(), 1);
```

## 3. Non-negotiable rules

- Both sides of a conversion must share one `Dimension`; otherwise the call returns
  `SawoError::DimensionMismatch` (`src/quantity.rs:88-94`).
- `add` and `sub` require the same `UnitCode`; convert one operand first
  (`src/quantity.rs:105-113`).
- Always pass an explicit `Rounding`. `Rounding::default()` is `HalfUp`, but no operation
  applies it for you (`src/factor.rs:44-56`).
- Keep the amount as an `i64` count in the chosen unit. Do not pass a fractional value.
- Register a custom unit through `Unit::try_from` so the code and factor are validated
  (`src/unit.rs:40-50`).
- Keep `laravel-rust` at `0.3.0`; the package manifest requires it (`Cargo.toml:42`).

## 4. Footguns

- **Mixed units in arithmetic:** `1 kg` plus `1 g` fails; convert the gram value to kilograms
  first (`src/quantity.rs:105-113`).
- **Mixed dimensions:** `g` to `ml` fails even though both are metric. Dimension, not the
  metric prefix, decides convertibility (`src/quantity.rs:88-94`).
- **`to_base` fixes the mode:** it always uses `Rounding::HalfUp`, unlike `convert_to`
  (`src/quantity.rs:59-63`).
- **`scale` keeps the unit:** multiplying by a factor changes the amount only; it does not
  change the unit code (`src/quantity.rs:50-56`).
- **Display is not a parser:** `"1250 g"` is output only; the package does not read it back.
- **The provider creates no table:** the migration directory holds only `.gitkeep`
  (`src/provider.rs:11`).
- **Two variants have no trigger:** `InvalidScale` and `NegativeQuantity` exist in
  `SawoError` but no operation returns them at `0.1.1` (`src/error.rs:50-62`).

## 5. Reference map

| Need | Read |
| --- | --- |
| Signatures, returns, failures | [references/api.md](references/api.md) |
| Task recipes | [references/recipes.md](references/recipes.md) |
| Errors and integration pitfalls | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Conversion and rounding model | [references/internals.md](references/internals.md) |
| Versions, drivers, features | [references/compatibility.md](references/compatibility.md) |
| Coverage, drift, probes | [references/evidence.md](references/evidence.md) |
| Canonical docs | [../../../docs/introduction.md](../../../docs/introduction.md), [../../../docs/usage.md](../../../docs/usage.md) |

## 6. Verification

Run from the package root:

```sh
cargo test -p sawomatang-laravel --all-targets --features sqlite
cargo test -p sawomatang-laravel --doc --features sqlite
```

Expected: 13 unit tests, 1 integration test, and 2 doctests pass. For an application
integration, assert a known value, for example
`Quantity::new(2, UnitCode::new("kg")?).convert_to(&registry, &UnitCode::new("g")?, Rounding::HalfUp)`
equals `2_000 g` (`src/lib.rs:70-78`).
