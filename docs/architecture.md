# Architecture

The package is a conversion library inside a Laravel for Rust package shell. The conversion
modules do not import the framework; the provider is the only framework-facing file.

Package `sawomatang-laravel` `0.1.1`, commit `61f324b`.

## Module layout

```text
src/
├── lib.rs        re-exports, base constants, doctest
├── dimension.rs  Dimension and its base units
├── unit_code.rs  UnitCode normalization
├── factor.rs     Factor, Rounding, divide_rounded
├── unit.rs       Unit and the tuple conversion
├── quantity.rs   Quantity arithmetic and conversion
├── registry.rs   UnitRegistry lookup and factors
├── error.rs      SawoError, SawoResult
└── provider.rs   SawomatangServiceProvider
```

`src/lib.rs` re-exports `Dimension`, `SawoError`, `SawoResult`, `Factor`, `Rounding`,
`SawomatangServiceProvider`, `Quantity`, `UnitRegistry`, `Unit`, and `UnitCode`, and adds the
`base` module (`src/lib.rs:39-60`).

## Public surface

| Kind | Names |
| --- | --- |
| Types | `Dimension`, `UnitCode`, `Factor`, `Unit`, `Quantity`, `UnitRegistry`, `Rounding` |
| Error | `SawoError`, `SawoResult<T>` |
| Provider | `SawomatangServiceProvider` |
| Constants | `base::MASS`, `base::VOLUME`, `base::COUNT`, `base::TIME`, `base::LENGTH` |

Private fields: a `Quantity` is built with `Quantity::new`, whose signature cannot fail. Every
other constructor that can create an invalid value returns `Result`.

## Invariants

| Invariant | Failure when broken |
| --- | --- |
| A unit code is 1 to 16 bytes of ASCII alphanumeric characters or `_`, trimmed and lowercased. | Encoding-specific or empty codes would split the same unit. |
| A factor has a positive numerator and denominator. | A zero or negative factor would reverse or erase a conversion. |
| A conversion requires one dimension on both sides. | Mass would convert to volume. |
| `add` and `sub` require one unit code. | `1 kg + 1 g` would silently treat the operands as equal units. |
| Conversion multiplies by both factors and divides once, then rounds once. | Rounding each step would compound error. |
| Intermediate arithmetic uses `i128`; the result is checked into `i64`. | A large amount would wrap. |
| The registry rejects a duplicate code. | A lookup would depend on insertion order. |
| `to_base` uses the dimension's base unit and `Rounding::HalfUp`. | Callers could not predict the base amount. |

## Conversion algorithm

For a quantity `q` in `source` and a target `target` with the same dimension,
`convert_with` computes (`src/quantity.rs:88-103`):

```text
numerator   = q.amount * source.factor.numerator   * target.factor.denominator
denominator =           source.factor.denominator * target.factor.numerator
amount      = divide_rounded(numerator, denominator, rounding)
```

`divide_rounded` works on magnitudes, applies the mode, reapplies the sign, and checks
`i64` (`src/factor.rs:58-89`). `factor_between` returns the same ratio as a
`Factor` without converting an amount (`src/registry.rs:78-99`).

## Lifecycle

1. Build a `UnitRegistry`, usually `UnitRegistry::standard()`, or start from
   `UnitRegistry::empty()` and register units.
2. Build a `Quantity` from an `i64` and a `UnitCode`.
3. Convert, scale, add, subtract, or format.
4. Serialize with Serde when the value crosses a boundary.

The provider lifecycle is separate: `register` adds the empty migration directory and calls
`discover` (`src/provider.rs:11`). No table and no model exist.

## Concurrency and persistence

A `UnitRegistry` is an owned `Vec<Unit>` with no lock or shared state. The crate performs no
I/O and holds no cache, so it has no retry policy and no idempotency key. Persisting a
registry or a quantity is the application's job.

## Boundary with Laravel for Rust

`src/provider.rs` is the only file that imports `laravel` (`src/provider.rs:1-2`), and
`SawoError::Database` wraps `laravel::Error` (`src/error.rs:68`). The rest of the crate uses
`serde` and `thiserror`. A consumer can use the conversion types without booting an
application.

## Sources

- `src/lib.rs:39-60` — re-exports and constants.
- `src/quantity.rs:88-103` — the conversion formula.
- `src/factor.rs:58-89` — rounding and overflow checks.
- `src/registry.rs:20-99` — standard units and factor lookup.
- `src/provider.rs:11` — provider registration.
- `src/error.rs:66-75` — the framework error bridge.
