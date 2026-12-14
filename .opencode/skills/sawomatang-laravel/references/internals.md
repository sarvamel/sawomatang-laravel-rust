# Internals

Scope: the model a caller needs to predict public results. Version: `0.1.1` (`61f324b`).
Mirrors: `docs/architecture.md`.

## Representation

`Quantity` stores `amount: i64` and `unit: UnitCode` (`src/quantity.rs:10`). `Unit` stores a
validated `UnitCode`, a `Dimension`, and a `Factor` (`src/unit.rs:8`). `Factor` stores
`numerator: i64` and `denominator: i64` (`src/factor.rs:10`). `UnitCode` wraps a normalized
`String` (`src/unit_code.rs:10`). No field is public.

## Rounding

`divide_rounded(numerator, denominator, rounding)` works on magnitudes and applies the sign
after rounding (`src/factor.rs:58-89`):

1. Compute `quotient` and `remainder`.
2. `Down`: never bump.
3. `Up`: bump when `remainder != 0`.
4. `HalfUp`: bump when `2 * remainder >= denominator`.
5. `HalfEven`: bump when `2 * remainder > denominator`, or when equal and the quotient is odd.
6. Reapply the sign and check `i64`.

`500 mg` to grams is `0.5 g`, so `HalfUp` and `Up` give `1`, while `HalfEven` and `Down` give
`0` (`src/lib.rs:132-191`).

## Conversion

For a quantity `q`, source unit `s`, and target unit `t` in one dimension
(`src/quantity.rs:88-103`):

```text
numerator   = q.amount * s.factor.numerator   * t.factor.denominator
denominator =           s.factor.denominator * t.factor.numerator
amount      = divide_rounded(numerator, denominator, rounding)
```

The source factor converts to base units, and the target factor converts from base units, so
the division happens once. `factor_between` computes the same ratio without an amount
(`src/registry.rs:78-99`).

## Registry

`UnitRegistry::standard()` registers twelve units in one fixed order (`src/registry.rs:20-44`).
Lookup is a linear scan over a `Vec<Unit>` (`src/registry.rs:57-60`), so registering many
custom units makes each lookup linear in the number of units. `register` rejects a duplicate
code (`src/registry.rs:46-55`).

## Overflow

Every conversion and scale multiplies in `i128`, rounds, then checks the `i64` result
(`src/factor.rs:58-89`). `add` and `sub` use `checked_add` and `checked_sub`
(`src/quantity.rs:36-48`). An overflow returns `SawoError::Overflow`; the package never wraps.

## Framework boundary

`SawomatangServiceProvider` registers the migration directory and calls `discover`
(`src/provider.rs:11`). The value modules import no `laravel` type. `SawoError::Database`
wraps `laravel::Error` for callers that bridge framework errors (`src/error.rs:66-75`). There
is no state, no I/O, no background task, and no concurrency primitive.

## Sources

- `src/factor.rs:10-89` — factor, rounding, and overflow.
- `src/quantity.rs:10-119` — representation, conversion, and arithmetic.
- `src/registry.rs:8-99` — registry and factor lookup.
- `src/unit_code.rs:10-49` — code normalization.
- `src/provider.rs:11` — provider boundary.
- `src/error.rs:66-75` — framework error bridge.
