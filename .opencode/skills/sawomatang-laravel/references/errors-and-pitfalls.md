# Errors and pitfalls

Scope: failure modes of `sawomatang-laravel` and integration mistakes. Version: `0.1.1`
(`61f324b`). Mirrors: `docs/errors.md`.

## Error contract

`SawoError` is the only error type. Match on the variant, not on the `Display` message
(`src/error.rs:6`). The package has no error code and no HTTP status. `SawoError` does not
implement `PartialEq`, so compare variants with `matches!`.

| Variant | Trigger | Recovery | Source |
| --- | --- | --- | --- |
| `InvalidUnitCode` | Code is empty, over 16 bytes, or has a disallowed byte. | Pass a normalized code such as `kg`. | `src/error.rs:9` |
| `UnknownUnit` | The registry has no unit with the code. | Use the standard registry or register it. | `src/error.rs:15` |
| `DuplicateUnit` | The code is already registered. | Reuse the existing unit. | `src/error.rs:21` |
| `DimensionMismatch` | Source and target dimensions differ. | Convert within one dimension. | `src/error.rs:27` |
| `UnitMismatch` | `add` or `sub` receives another unit. | Convert one operand first. | `src/error.rs:35` |
| `InvalidFactor` | A factor part is zero or negative. | Pass positive `i64` values. | `src/error.rs:43` |
| `InvalidScale` | No trigger at `0.1.1`. | Match for exhaustiveness only. | `src/error.rs:51` |
| `NegativeQuantity` | No trigger at `0.1.1`. | Match for exhaustiveness only. | `src/error.rs:59` |
| `Overflow` | An intermediate or final value does not fit. | Use smaller amounts or factors. | `src/error.rs:65` |
| `Database` | A `laravel::Error` was wrapped. | Handle the framework error. | `src/error.rs:68` |

## Pitfalls

### Using the metric prefix as the conversion rule

`g` and `ml` are both metric, but mass and volume do not convert. The registry checks
`Dimension` first (`src/quantity.rs:88-94`).

### Adding different units

`Quantity::new(1, kg).add(&Quantity::new(1, g))` fails with `UnitMismatch`. Convert the gram
quantity to kilograms, or convert both to grams, before adding
(`src/quantity.rs:105-113`).

### Expecting a prefix on `Display`

`Display` writes `"{amount} {unit}"` with no thousands separator, so `1_250 g` prints
`1250 g` (`src/quantity.rs:116-119`). Do not parse it.

### Assuming `to_base` takes a rounding mode

`to_base` has no `Rounding` parameter and always rounds half up
(`src/quantity.rs:58-63`). Use `convert_to` when the mode matters.

### Passing a fractional amount

The amount is `i64`. Convert `1.5 kg` to `1_500 g` before constructing the quantity; the
package has no float path.

### Relying on unused variants

`InvalidScale` and `NegativeQuantity` are part of the public enum but no operation returns
them (`src/error.rs:50-62`). A `match` must still cover them.

### Looking for a table

The provider registers `database/migrations`, which contains only `.gitkeep`. Do not look for
a `sawomatang_*` table (`src/provider.rs:11`).

## Sources

- `src/error.rs:2-75` — all variants and the framework bridge.
- `src/quantity.rs:50-119` — conversion, arithmetic, and display sites.
- `src/factor.rs:58-89` — overflow sites.
- `docs/errors.md` — the long-form table.
