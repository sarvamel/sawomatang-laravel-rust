# sawomatang-laravel

`sawomatang-laravel` menyediakan units, dimensions, and conversion factors untuk aplikasi Laravel for Rust.

Provider `SawoMatangServiceProvider` mendaftarkan migrasi package. Daftarkan provider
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
