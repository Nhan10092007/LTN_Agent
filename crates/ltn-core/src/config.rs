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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::*;

    #[test]
    fn default_config_works_without_files() {
        let temp = TempDir::new().expect("create temp dir");
        let cfg = AppConfig::load_with(temp.path(), None, |_| None).expect("load default config");

        assert_eq!(cfg, AppConfig::default());
        assert_eq!(cfg.llm.base_url, "http://localhost:11434/v1");
        assert_eq!(cfg.llm.model, "qwen2.5-coder:7b");
        assert_eq!(cfg.llm.api_key, None);
        assert_eq!(cfg.agent.max_steps, 15);
        assert_eq!(cfg.agent.effort, EffortLevel::Medium);
    }

    #[test]
    fn partial_toml_uses_defaults() {
        let temp = TempDir::new().expect("create temp dir");
        std::fs::write(
            temp.path().join("ltn.toml"),
            "[llm]\nmodel = \"llama3.1:8b\"\n",
        )
        .expect("write local config");

        let cfg = AppConfig::load_with(temp.path(), None, |_| None).expect("load partial config");

        assert_eq!(cfg.llm.model, "llama3.1:8b");
        assert_eq!(cfg.llm.base_url, "http://localhost:11434/v1");
        assert_eq!(cfg.agent.max_steps, 15);
        assert_eq!(cfg.policy, PolicyConfig::default());
    }

    #[test]
    fn precedence_env_over_local_over_global_over_default() {
        let cwd = TempDir::new().expect("create cwd temp dir");
        let global_dir = TempDir::new().expect("create global temp dir");
        let global_ltn_dir = global_dir.path().join("ltn");
        std::fs::create_dir_all(&global_ltn_dir).expect("create global ltn dir");

        std::fs::write(
            global_ltn_dir.join("config.toml"),
            "[llm]\nmodel = \"global-model\"\nbase_url = \"http://global:11434/v1\"\n",
        )
        .expect("write global config");

        // Only global config exists
        let from_global = AppConfig::load_with(cwd.path(), Some(global_dir.path()), |_| None)
            .expect("load global config");
        assert_eq!(from_global.llm.model, "global-model");
        assert_eq!(from_global.llm.base_url, "http://global:11434/v1");

        // Local config overrides global config
        std::fs::write(
            cwd.path().join("ltn.toml"),
            "[llm]\nmodel = \"local-model\"\n",
        )
        .expect("write local config");
        let from_local = AppConfig::load_with(cwd.path(), Some(global_dir.path()), |_| None)
            .expect("load local config");
        assert_eq!(from_local.llm.model, "local-model");
        assert_eq!(from_local.llm.base_url, "http://localhost:11434/v1");

        // Env vars override local config
        let from_env = AppConfig::load_with(cwd.path(), Some(global_dir.path()), |key| match key {
            "LTN_MODEL" => Some("env-model".to_string()),
            "LTN_BASE_URL" => Some("http://env:11434/v1".to_string()),
            "LTN_API_KEY" => Some("secret-token".to_string()),
            _ => None,
        })
        .expect("load env config");
        assert_eq!(from_env.llm.model, "env-model");
        assert_eq!(from_env.llm.base_url, "http://env:11434/v1");
        assert_eq!(from_env.llm.api_key.as_deref(), Some("secret-token"));
        assert!(!format!("{:?}", from_env.llm).contains("secret-token"));
    }

    #[test]
    fn parses_policy_globs_and_additional_workspaces() {
        let temp = TempDir::new().expect("create temp dir");
        std::fs::write(
            temp.path().join("ltn.toml"),
            r#"
[agent]
max_steps = 30
effort = "high"

[[agent.additional_workspaces]]
path = "../backend"
access = "read-only"

[[agent.additional_workspaces]]
path = "../shared-sdk"
access = "read-write"

[policy]
allow = ["Read(*)", "Shell(cargo test *)"]
ask = ["Shell(git push *)"]
deny = ["Read(.env*)"]
"#,
        )
        .expect("write full config");

        let cfg = AppConfig::load_with(temp.path(), None, |_| None).expect("load full config");

        assert_eq!(cfg.agent.max_steps, 30);
        assert_eq!(cfg.agent.effort, EffortLevel::High);
        assert_eq!(
            cfg.agent.additional_workspaces,
            vec![
                WorkspaceGrant {
                    path: PathBuf::from("../backend"),
                    access: WorkspaceAccess::ReadOnly,
                },
                WorkspaceGrant {
                    path: PathBuf::from("../shared-sdk"),
                    access: WorkspaceAccess::ReadWrite,
                },
            ]
        );
        assert_eq!(cfg.policy.allow, vec!["Read(*)", "Shell(cargo test *)"]);
        assert_eq!(cfg.policy.ask, vec!["Shell(git push *)"]);
        assert_eq!(cfg.policy.deny, vec!["Read(.env*)"]);
    }

    #[test]
    fn invalid_toml_returns_config_error() {
        let temp = TempDir::new().expect("create temp dir");
        std::fs::write(temp.path().join("ltn.toml"), "not = [valid toml")
            .expect("write invalid toml");

        let err = AppConfig::load_with(temp.path(), None, |_| None)
            .expect_err("invalid toml should fail");
        assert!(matches!(err, LtnError::Config(_)));
    }
}
