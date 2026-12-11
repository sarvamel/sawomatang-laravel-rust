# sawomatang-laravel-rust

Package Laravel for Rust untuk satuan, dimensi, dan konversi pada backend kafe `kedondongmasam`.

- Crate: `sawomatang-laravel`
- Provider: `SawoMatangServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Tipe

- `Dimension`: `Mass`, `Volume`, `Count`, `Time`, `Length`.
- `UnitCode`: kode satuan tervalidasi, mis. `g`, `kg`, `ml`, `pcs`.
- `Factor`: rasio positif untuk konversi.
- `Unit`: kode, dimensi, dan faktor ke satuan dasar.
- `Quantity`: jumlah integer dan satuan.
- `UnitRegistry`: daftar satuan dan operasi konversi.
- `Rounding`: `HalfUp`, `HalfEven`, `Down`, `Up`.

```rust
use sawomatang_laravel::{Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let liters = Quantity::new(3, UnitCode::new("l").unwrap());
let milliliters = liters
    .convert_to(&registry, &UnitCode::new("ml").unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(milliliters.amount(), 3_000);
```

Konversi memakai rasio eksak dan membulatkan sekali di akhir. Dimensi yang berbeda
ditolak, dan penjumlahan hanya boleh untuk satuan yang sama.

## Test

```sh
cargo test -p sawomatang-laravel --all-targets --features sqlite
cargo clippy -p sawomatang-laravel --all-targets --features sqlite -- -D warnings
```
