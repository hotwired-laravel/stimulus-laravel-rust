//! # Stimulus for Laravel Rust
//!
//! [Stimulus](https://stimulus.hotwired.dev) for [Laravel Rust](https://laravel.com/rust)
//! applications. The crate is tooling: it installs Stimulus in a Vite application, makes
//! controllers and publishes agent skills. It adds nothing to the application at runtime.
//!
//! Install the package by registering its service provider in `src/app.rs`:
//!
//! ```no_run
//! use laravel::Application;
//!
//! Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(stimulus::StimulusServiceProvider);
//!     });
//! ```

#![warn(missing_docs)]

mod frontend;
mod install;
mod make;
mod provider;
mod skills;

pub use crate::provider::StimulusServiceProvider;
