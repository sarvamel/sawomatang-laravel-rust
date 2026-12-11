//! Units, dimensions, and conversion factors for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`SawoMatangServiceProvider`] registers the package's migrations. Register it in
//! your application:
//!
//! ```no_run
//! use laravel::Application;
//! use sawomatang_laravel::SawoMatangServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SawoMatangServiceProvider);
//!     })
//!     .create();
//! ```

mod provider;

pub use provider::SawoMatangServiceProvider;
