//! Business rules. The gateway only translates HTTP into calls on `App`.
// Database rows are read as plain tuples (one tuple per query) and a few engine functions take every field of a provider call; naming each of
// them would add types that are used once.
#![allow(clippy::type_complexity, clippy::too_many_arguments)]
pub mod admin;
pub mod app;
pub mod auth;
pub mod crypto;
pub mod engines;
pub mod error;
pub mod exporter;
pub mod importer;
pub mod integrations;
pub mod records;

pub use app::{App, Ctx};
pub use error::{AppError, Res};
pub use integrations::ProviderUrls;
