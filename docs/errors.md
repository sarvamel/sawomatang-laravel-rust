# Errors

Every fallible unit operation returns `Result<T, SawoError>`. `SawoError` implements
`std::error::Error` through `thiserror` and derives `Clone` and `Debug`; it does not implement
`PartialEq` (`src/error.rs:4-6`).

Package `sawomatang-laravel` `0.1.1`, commit `61f324b`.

## Error shape

```rust
use sawomatang_laravel::{Quantity, SawoError, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let error = Quantity::new(10, UnitCode::new("g").unwrap())
    .convert_to(&registry, &UnitCode::new("ml").unwrap(), sawomatang_laravel::Rounding::HalfUp)
    .unwrap_err();

assert!(matches!(error, SawoError::DimensionMismatch { .. }));
```

`Display` produces the message declared on each variant. The variant, not the message text, is
the stable contract. The package does not carry an HTTP status or an error code.

`SawoResult<T>` is an alias for `Result<T, SawoError>` (`src/error.rs:2`).

## Errors

### `InvalidUnitCode`

| Item | Value |
| --- | --- |
| Cause | The code is empty or longer than 16 bytes, or contains a byte that is not ASCII alphanumeric or `_`, after trimming and lowercasing. |
| Retryable | No |
| Recovery | Pass a code such as `g`, `kg`, `ml`, or `pcs`. |
| Message | `a unit code must be 1 to 16 bytes, found \`{code}\`` |
| Source | `src/error.rs:8-12`, `src/unit_code.rs:14-23` |

The message names only the length rule. The character rule is enforced in
`src/unit_code.rs:19-21` and is not shown in the message.

### `UnknownUnit`

| Item | Value |
| --- | --- |
| Cause | The registry has no unit with the requested code. |
| Retryable | No |
| Recovery | Use `UnitRegistry::standard()` or register the unit. |
| Message | `unit \`{code}\` is not registered` |
| Source | `src/error.rs:14-18`, `src/registry.rs:63-66` |

### `DuplicateUnit`

| Item | Value |
| --- | --- |
| Cause | `UnitRegistry::register` receives a code that already exists. |
| Retryable | No |
| Recovery | Reuse the existing unit. |
| Message | `unit \`{code}\` is already registered` |
| Source | `src/error.rs:20-24`, `src/registry.rs:47-55` |

### `DimensionMismatch`

| Item | Value |
| --- | --- |
| Cause | A conversion or `factor_between` call mixes dimensions such as mass and volume. |
| Retryable | No |
| Recovery | Convert to a unit of the same dimension. |
| Message | `cannot convert {from} to {to}` |
| Source | `src/error.rs:26-32`, `src/quantity.rs:89-94`, `src/registry.rs:84-89` |

### `UnitMismatch`

| Item | Value |
| --- | --- |
| Cause | `add` or `sub` receives a different unit code. |
| Retryable | No |
| Recovery | Convert one operand to the other unit before the operation. |
| Message | `units \`{left}\` and \`{right}\` are different` |
| Source | `src/error.rs:34-40`, `src/quantity.rs:105-113` |

### `InvalidFactor`

| Item | Value |
| --- | --- |
| Cause | `Factor::new` receives a numerator or denominator that is zero or negative. |
| Retryable | No |
| Recovery | Pass positive `i64` values. |
| Message | `a conversion factor needs a positive numerator and denominator, found {numerator}/{denominator}` |
| Source | `src/error.rs:42-48`, `src/factor.rs:17-22` |

### `InvalidScale`

| Item | Value |
| --- | --- |
| Cause | Defined in the enum, but no operation returns it at `0.1.1`. |
| Retryable | — |
| Recovery | Match it for exhaustiveness; do not expect it. |
| Message | `a scale factor needs a positive numerator and denominator, found {numerator}/{denominator}` |
| Source | `src/error.rs:50-56` |

`Quantity::scale` takes an already validated `Factor`, so the variant has no trigger at this
version.

### `NegativeQuantity`

| Item | Value |
| --- | --- |
| Cause | Defined in the enum, but no operation returns it at `0.1.1`. |
| Retryable | — |
| Recovery | Match it for exhaustiveness; do not expect it. |
| Message | `quantity must be zero or more, found {amount}` |
| Source | `src/error.rs:58-62` |

Negative quantities are valid in conversion, `add`, `sub`, and `scale`, so no operation
rejects them at this version.

### `Overflow`

| Item | Value |
| --- | --- |
| Cause | An `i128` intermediate or the final `i64` value does not fit. |
| Retryable | No |
| Recovery | Use a smaller amount or a smaller factor. |
| Message | `unit arithmetic overflowed` |
| Source | `src/error.rs:64-65`, `src/factor.rs:58-89` |

### `Database`

| Item | Value |
| --- | --- |
| Cause | A `laravel::Error` was converted with `From<laravel::Error>`. |
| Retryable | Depends on the wrapped framework error. |
| Recovery | Handle or display the wrapped error. |
| Message | `the unit store failed: {0}` |
| Source | `src/error.rs:67-68`, `src/error.rs:71-75` |

The unit operations do not call the framework, so this variant is reserved for code that
wraps a framework error in a `SawoError`.

## Retry summary

No variant describes a transient condition. The crate performs no I/O, so a plain retry
without a changed input repeats the same error.

## Sources

- `src/error.rs:2-75` — the alias, the enum, and the framework conversion.
- `src/unit_code.rs:14-23` — code validation.
- `src/factor.rs:17-22` — factor validation.
- `src/registry.rs:47-99` — duplicate, lookup, and dimension errors.
- `src/quantity.rs:88-113` — conversion and arithmetic errors.
