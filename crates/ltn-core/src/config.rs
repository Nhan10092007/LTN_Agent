// mod is used to add the module into the worktree
// mod dùng để đăng ký file con cho file cha
mod agent;
mod llm;
mod policy;

pub use agent::{AgentConfig, EffortLevel, WorkspaceAccess, WorkspaceGrant};
pub use llm::LlmConfig;
pub use policy::PolicyConfig;

use serde::{Deserialize, Serialize};
use std::path::Path;

// Cùng cấp thì dùng use crate::...
use crate::error::{LtnError, Result};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppConfig {
    pub llm: LlmConfig,
    pub agent: AgentConfig,
    pub policy: PolicyConfig,
}

impl AppConfig {
    // Nạp config từ ổ đĩa + biến môi trường của hệ thống
    pub fn load(cwd: &Path) -> Result<Self> {
        let global_dir = dirs::config_dir();
        Self::load_with(cwd, global_dir.as_deref(), |key| std::env::var(key).ok())
    }

    pub fn load_with<F>(cwd: &Path, global_config_dir: Option<&Path>, env_get: F) -> Result<Self>
    where
        F: Fn(&str) -> Option<String>,
    {
        let local_path = cwd.join("ltn.toml");
        let global_path = global_config_dir.map(|dir| dir.join("ltn").join("config.toml"));

        let mut config = if local_path.is_file() {
            Self::from_file(&local_path)?
        } else if let Some(path) = global_path.filter(|p| p.is_file()) {
            Self::from_file(&path)?
        } else {
            Self::default()
        };

        // Ghi đè bằng biến môi trường (bỏ qua nếu rỗng)
        if let Some(base_url) = env_get("LTN_BASE_URL").filter(|v| !v.trim().is_empty()) {
            config.llm.base_url = base_url;
        }
        if let Some(model) = env_get("LTN_MODEL").filter(|v| !v.trim().is_empty()) {
            config.llm.model = model;
        }
        if let Some(api_key) = env_get("LTN_API_KEY").filter(|v| !v.trim().is_empty()) {
            config.llm.api_key = Some(api_key);
        }

        Ok(config)
    }

    fn from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        toml::from_str(&content)
            .map_err(|err| LtnError::Config(format!("Failed to parse '{}': {err}", path.display())))
    }
}
