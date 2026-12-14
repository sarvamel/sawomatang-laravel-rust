# Recipes

Scope: complete tasks with `sawomatang-laravel`. Version: `0.1.1` (`61f324b`).
Mirrors: `docs/usage.md`.

## Convert a recipe amount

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

## Convert a volume to millilitres

```rust
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let litres = Quantity::new(3, UnitCode::new("l").unwrap());
let millilitres = registry
    .convert(&litres, &UnitCode::new("ml").unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(millilitres.amount(), 3_000);
```

`UnitRegistry::convert` delegates to `Quantity::convert_to` (`src/registry.rs:73-76`).

## Normalise everything to the base unit

```rust
use sawomatang_laravel::{Quantity, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();

assert_eq!(Quantity::new(2, UnitCode::new("kg").unwrap()).to_base(&registry).unwrap(), 2_000);
assert_eq!(Quantity::new(90, UnitCode::new("min").unwrap()).to_base(&registry).unwrap(), 5_400);
```

`to_base` always rounds half up (`src/quantity.rs:58-63`).

## Apply a percentage with exact factors

```rust
use sawomatang_laravel::{Factor, Quantity, Rounding, UnitCode};

let scaled = Quantity::new(150, UnitCode::new("ml").unwrap())
    .scale(Factor::new(105, 100).unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(scaled.amount(), 158);
assert_eq!(scaled.unit().as_str(), "ml");
```

## Register a dozen

```rust
use sawomatang_laravel::{Dimension, Unit, UnitCode, UnitRegistry};

let mut registry = UnitRegistry::standard();
registry
    .register(Unit::try_from(("dozen", Dimension::Count, 12, 1)).unwrap())
    .unwrap();

let factor = registry
    .factor_between(&UnitCode::new("dozen").unwrap(), &UnitCode::new("pcs").unwrap())
    .unwrap();

assert_eq!(factor.numerator(), 12);
assert_eq!(factor.denominator(), 1);
```

## Sum line items

```rust
use sawomatang_laravel::{Quantity, UnitCode};

let unit = UnitCode::new("pcs").unwrap();
let total = Quantity::new(3, unit.clone())
    .add(&Quantity::new(4, unit.clone()))
    .unwrap()
    .add(&Quantity::new(5, unit))
    .unwrap();

assert_eq!(total.amount(), 12);
```

## Register the package

```rust
use laravel::Application;
use sawomatang_laravel::SawomatangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SawomatangServiceProvider);
    })
    .create();
```

The provider registers an empty migration directory; skip it when the application does not run
package migrations (`src/provider.rs:11`).

## Sources

- `docs/usage.md` — canonical recipes.
- `src/quantity.rs:36-119` — conversion, scale, arithmetic, display.
- `src/registry.rs:12-99` — registration and factor lookup.
- `src/provider.rs:11` — provider registration.
