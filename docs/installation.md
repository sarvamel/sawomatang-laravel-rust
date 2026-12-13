# Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
sawomatang-laravel = "0.1"
```

Daftarkan provider di aplikasi:

```rust
use laravel::Application;
use sawomatang_laravel::SawomatangServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(SawomatangServiceProvider);
    })
    .create();
```

Jalankan migrasi aplikasi:

```sh
laravel migrate
```

Provider mendaftarkan direktori migrasi package. Package tidak memilih driver database;
aplikasi mengaktifkan driver pada dependency `laravel-rust` miliknya, misalnya
`database-postgres` atau `database-sqlite`.
