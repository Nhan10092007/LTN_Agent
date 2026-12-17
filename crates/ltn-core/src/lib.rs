pub mod config;
pub mod error;
pub mod instructions;

pub use config::AppConfig;
pub use error::{LtnError, Result};
pub use instructions::ProjectInstructions;

pub fn agent_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
