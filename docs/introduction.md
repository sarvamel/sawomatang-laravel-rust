# sawomatang-laravel

`sawomatang-laravel` menyediakan satuan, dimensi, dan faktor konversi untuk package
Laravel for Rust di backend kafe `kedondongmasam`.

Provider `SawoMatangServiceProvider` mendaftarkan migrasi kosong. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use sawomatang_laravel::SawoMatangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SawoMatangServiceProvider);
    })
    .create();
```

## Satuan standar

`UnitRegistry::standard()` mendaftarkan:

| Dimensi | Satuan dasar | Satuan lain |
| --- | --- | --- |
| Massa | `g` | `mg`, `kg` |
| Volume | `ml` | `l` |
| Jumlah | `pcs` | |
| Waktu | `s` | `min`, `h` |
| Panjang | `mm` | `cm`, `m` |

## Operasi

```rust
use sawomatang_laravel::{Factor, Quantity, Rounding, UnitCode, UnitRegistry};

let registry = UnitRegistry::standard();
let recipe = Quantity::new(2, UnitCode::new("kg").unwrap());

assert_eq!(recipe.to_base(&registry).unwrap(), 2_000);

let scaled = recipe
    .scale(Factor::new(105, 100).unwrap(), Rounding::HalfUp)
    .unwrap();

assert_eq!(scaled.amount(), 2);
```

`Quantity::add` dan `Quantity::sub` menolak satuan yang berbeda. `convert_to`
menolak dimensi yang berbeda. Semua pembulatan eksplisit; tidak ada `f64`.

## Instalasi

Selama package belum dipublikasikan, gunakan path dependency ke direktori sibling:

```toml
[dependencies]
sawomatang-laravel = { path = "../sawomatang-laravel-rust" }
```
