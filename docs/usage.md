# Usage

Each section solves one task. The examples use `sawomatang-laravel` `0.1.8` and can run as a
binary or a test module.

## Convert between units

`Quantity::convert_to` looks up both units, requires one dimension, multiplies by the source
factor and the target denominator, and rounds once (`src/quantity.rs:66-103`).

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

## Choose a rounding mode

A conversion produces a fractional base unit, so the caller passes the mode
(`src/factor.rs:46-56`):

```rust
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let half = Quantity::new(500, UnitCode::new("mg").unwrap());

assert_eq!(half.convert_to(&registry, &UnitCode::new("g").unwrap(), Rounding::HalfUp).unwrap().amount(), 1);
assert_eq!(half.convert_to(&registry, &UnitCode::new("g").unwrap(), Rounding::HalfEven).unwrap().amount(), 0);
assert_eq!(half.convert_to(&registry, &UnitCode::new("g").unwrap(), Rounding::Down).unwrap().amount(), 0);
assert_eq!(half.convert_to(&registry, &UnitCode::new("g").unwrap(), Rounding::Up).unwrap().amount(), 1);
```

Rounding happens on the magnitude and the sign is applied after
(`src/factor.rs:58-89`), so `-500 mg` under `Up` becomes `-1 g` and under `Down` becomes
`0 g`.

## Convert to the base unit

`Quantity::to_base` converts to the base unit of the quantity's dimension and always uses
`Rounding::HalfUp` (`src/quantity.rs:59-63`).

```rust
use sawomatang_laravel::{Quantity, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let recipe = Quantity::new(2, UnitCode::new("kg").unwrap());

assert_eq!(recipe.to_base(&registry).unwrap(), 2_000);
```

## Scale an amount without changing its unit

`Quantity::scale` multiplies by a `Factor` and rounds once (`src/quantity.rs:50-56`). It keeps
the unit code.

```rust
use sawomatang_laravel::{Factor, Quantity, Rounding, UnitCode};

let fifteen_percent_up = Quantity::new(150, UnitCode::new("ml").unwrap())
    .scale(Factor::new(105, 100).unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(fifteen_percent_up.amount(), 158);
assert_eq!(fifteen_percent_up.unit().as_str(), "ml");
```

## Add and subtract quantities

`add` and `sub` require the same `UnitCode`; the result keeps that unit
(`src/quantity.rs:36-48`).

```rust
use sawomatang_laravel::{Quantity, SawoError, UnitCode};

let first = Quantity::new(1, UnitCode::new("kg").unwrap());
let second = Quantity::new(1, UnitCode::new("kg").unwrap());

assert_eq!(first.add(&second).unwrap().amount(), 2);
assert_eq!(first.sub(&second).unwrap().amount(), 0);

let error = first
    .add(&Quantity::new(1, UnitCode::new("g").unwrap()))
    .unwrap_err();
assert!(matches!(error, SawoError::UnitMismatch { .. }));
```

## Register a custom unit

`Unit::try_from` validates the code and the factor. `UnitRegistry::register` rejects a
duplicate code (`src/unit.rs:40-50`, `src/registry.rs:46-55`).

```rust
use sawomatang_laravel::{Dimension, SawoError, Unit, UnitCode, UnitRegistry};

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

## Read a factor without converting

`UnitRegistry::factor_between` returns the factor from one registered code to another and
rejects mixed dimensions (`src/registry.rs:78-99`).

```rust
use sawomatang_laravel::{UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let factor = registry
    .factor_between(&UnitCode::new("kg").unwrap(), &UnitCode::new("g").unwrap())
    .unwrap();

assert_eq!(factor.numerator(), 1_000);
assert_eq!(factor.denominator(), 1);
```

## Format and serialize

`Display` prints `"{amount} {unit}"` (`src/quantity.rs:116-119`). Serde writes a
`Quantity` as an object, a `UnitCode` as a string, and a `Factor` as an object. `serde_json`
is not a dependency of this package, so add it to the application before running the second
assertion.

```rust
use sawomatang_laravel::{Quantity, UnitCode};

let quantity = Quantity::new(1_250, UnitCode::new("g").unwrap());

assert_eq!(quantity.to_string(), "1250 g");
assert_eq!(
    serde_json::to_string(&quantity).unwrap(),
    r#"{"amount":1250,"unit":"g"}"#
);
```

## Failure modes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `DimensionMismatch` | The source and target units measure different dimensions. | Convert to a unit of the same dimension. |
| `UnitMismatch` | `add` or `sub` received a different unit code. | Convert one side before the operation. |
| `UnknownUnit` | The registry has no unit with the requested code. | Use the standard registry or register the unit. |
| `DuplicateUnit` | The code is already registered. | Reuse the existing unit. |
| `Overflow` | The `i128` intermediate or the `i64` result does not fit. | Use a smaller amount or factor. |

## Sources

- `src/quantity.rs:36-119` — conversion, scaling, arithmetic, and display.
- `src/registry.rs:12-99` — registration, lookup, and factors.
- `src/factor.rs:15-89` — factors, rounding, and `divide_rounded`.
- `src/lib.rs:62-248` — the tests behind every expected value above.
