# API

Scope: the public surface of `sawomatang-laravel`. Version: `0.1.1` (`61f324b`).
Mirrors: `README.md#api` and `docs/usage.md`.

## Types

### `Dimension`

| Item | Value |
| --- | --- |
| Shape | `enum Dimension { Mass, Volume, Count, Time, Length }` |
| Base units | `g`, `ml`, `pcs`, `s`, `mm` |
| Method | `base_unit(self) -> &'static str` |
| Traits | `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`, `Serialize`, `Deserialize`, `Display` |
| Source | `src/dimension.rs:8-44` |

### `UnitCode`

| Item | Value |
| --- | --- |
| Shape | `struct UnitCode(String)` with a private field |
| Constructor | `UnitCode::new(code: impl Into<String>) -> Result<UnitCode, SawoError>`; trims, lowercases, and accepts 1–16 bytes of ASCII alphanumeric or `_` |
| Accessor | `as_str(&self) -> &str` |
| Serde | Serializes as a string and validates on deserialize |
| Source | `src/unit_code.rs:10-49` |

### `Factor`

| Item | Value |
| --- | --- |
| Shape | `struct Factor { numerator: i64, denominator: i64 }` with private fields |
| Constructors | `Factor::new(numerator: i64, denominator: i64) -> Result<Factor, SawoError>`, `Factor::one() -> Factor` |
| Accessors | `numerator(self) -> i64`, `denominator(self) -> i64` |
| Traits | `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`, `Serialize`, `Deserialize` |
| Source | `src/factor.rs:10-41` |

### `Rounding`

| Item | Value |
| --- | --- |
| Shape | `enum Rounding { HalfUp, HalfEven, Down, Up }` |
| Default | `HalfUp` |
| Serde | snake_case names |
| Source | `src/factor.rs:44-56` |

### `Unit`

| Item | Value |
| --- | --- |
| Shape | `struct Unit { code: UnitCode, dimension: Dimension, factor: Factor }` with private fields |
| Constructor | `Unit::new(code, dimension, factor) -> Unit` |
| Conversion | `TryFrom<(&str, Dimension, i64, i64)>` validates the code and factor |
| Accessors | `code(&self) -> &UnitCode`, `dimension(&self) -> Dimension`, `factor(&self) -> Factor` |
| Source | `src/unit.rs:8-50` |

### `Quantity`

| Item | Value |
| --- | --- |
| Shape | `struct Quantity { amount: i64, unit: UnitCode }` with private fields |
| Constructor | `Quantity::new(amount: i64, unit: UnitCode) -> Quantity` |
| Accessors | `amount(&self) -> i64`, `unit(&self) -> &UnitCode` |
| Predicate | `is_zero(&self) -> bool` |
| Traits | `Clone`, `Debug`, `PartialEq`, `Eq`, `Serialize`, `Deserialize`, `Display` |
| Source | `src/quantity.rs:10-119` |

### `UnitRegistry`

| Item | Value |
| --- | --- |
| Shape | `struct UnitRegistry { units: Vec<Unit> }` with a private field |
| Constructors | `UnitRegistry::empty()`, `UnitRegistry::standard()` (12 units) |
| Traits | `Clone`, `Debug`, `Default`, `PartialEq`, `Eq` |
| Source | `src/registry.rs:8-99` |

### `SawoError` and `SawoResult`

| Item | Value |
| --- | --- |
| Shape | `enum SawoError` with 10 variants; `type SawoResult<T> = Result<T, SawoError>` |
| Traits | `Clone`, `Debug`, `Error`; no `PartialEq` |
| Source | `src/error.rs:2-75` |

### `SawomatangServiceProvider`

| Item | Value |
| --- | --- |
| Shape | `pub struct SawomatangServiceProvider;` |
| Implements | `ServiceProvider`; `register` adds `database/migrations` and calls `discover` |
| Source | `src/provider.rs:7-14` |

### `base`

| Constant | Value |
| --- | --- |
| `base::MASS` | `"g"` |
| `base::VOLUME` | `"ml"` |
| `base::COUNT` | `"pcs"` |
| `base::TIME` | `"s"` |
| `base::LENGTH` | `"mm"` |

Source: `src/lib.rs:49-60`.

## Methods

| Method | Signature | Returns | Failures | Source |
| --- | --- | --- | --- | --- |
| `Quantity::add` | `fn(&self, &Quantity) -> Result<Quantity, SawoError>` | sum in `self` unit | `UnitMismatch`, `Overflow` | `src/quantity.rs:37` |
| `Quantity::sub` | `fn(&self, &Quantity) -> Result<Quantity, SawoError>` | difference in `self` unit | `UnitMismatch`, `Overflow` | `src/quantity.rs:44` |
| `Quantity::scale` | `fn(&self, Factor, Rounding) -> Result<Quantity, SawoError>` | scaled amount, same unit | `Overflow` | `src/quantity.rs:51` |
| `Quantity::to_base` | `fn(&self, &UnitRegistry) -> Result<i64, SawoError>` | base-unit amount, `HalfUp` | `UnknownUnit`, `Overflow` | `src/quantity.rs:59` |
| `Quantity::convert_to` | `fn(&self, &UnitRegistry, &UnitCode, Rounding) -> Result<Quantity, SawoError>` | quantity in target unit | `UnknownUnit`, `DimensionMismatch`, `Overflow` | `src/quantity.rs:66` |
| `Quantity::convert_to_unit` | `fn(&self, &UnitRegistry, &Unit, Rounding) -> Result<Quantity, SawoError>` | quantity in target unit | `UnknownUnit`, `DimensionMismatch`, `Overflow` | `src/quantity.rs:78` |
| `UnitRegistry::register` | `fn(&mut self, Unit) -> Result<(), SawoError>` | — | `DuplicateUnit` | `src/registry.rs:47` |
| `UnitRegistry::unit` | `fn(&self, &UnitCode) -> Option<&Unit>` | lookup | — | `src/registry.rs:58` |
| `UnitRegistry::require` | `fn(&self, &UnitCode) -> Result<&Unit, SawoError>` | lookup | `UnknownUnit` | `src/registry.rs:63` |
| `UnitRegistry::units` | `fn(&self) -> &[Unit]` | slice | — | `src/registry.rs:69` |
| `UnitRegistry::convert` | `fn(&self, &Quantity, &UnitCode, Rounding) -> Result<Quantity, SawoError>` | delegates to `convert_to` | same as `convert_to` | `src/registry.rs:74` |
| `UnitRegistry::factor_between` | `fn(&self, &UnitCode, &UnitCode) -> Result<Factor, SawoError>` | factor `from → to` | `UnknownUnit`, `DimensionMismatch`, `Overflow` | `src/registry.rs:80` |

## Example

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

## Sources

- `src/lib.rs:39-60` — re-exports and base constants.
- `src/dimension.rs`, `src/unit_code.rs`, `src/factor.rs`, `src/unit.rs` — value types.
- `src/quantity.rs`, `src/registry.rs` — operations.
- `src/error.rs` — error variants.
