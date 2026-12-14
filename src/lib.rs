//! Laravel Rust SaaS Kit — 100% open-source (MIT) SaaS starter kit library.
//!
//! A modular monolith on Laravel for Rust: identity, organizations and
//! tenancy, billing, durable workflows, files, notifications, AI gateway
//! and platform administration. See the public docs at `/docs` and the
//! capability catalog at `/api/capabilities`.

/// Business actions (tenancy, billing, metering, audit, notify, webhooks).
pub mod actions;
mod app;
/// Typed framework configuration sections.
pub mod config;
mod console;
/// Typed application events.
pub mod events;
/// Native feature-flag definitions (full build).
#[cfg(feature = "pro")]
pub mod features;
/// HTTP layer: handlers, middleware and guards.
pub mod http;
/// Queued application jobs.
pub mod jobs;
/// Event listeners.
pub mod listeners;
/// Mailables.
pub mod mail;
/// Typed Eloquent-style models.
pub mod models;
/// Web and API route registration.
pub mod routes;
/// Database seeders (demo and test data).
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
/// Shared support services (billing, tenancy, providers, catalog).
pub mod support;
/// Test helpers.
pub mod testing;
/// Durable workflows.
pub mod workflows;

pub use app::{SaaSKitProvider, configure, configure_auth, create};
