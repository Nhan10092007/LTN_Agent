use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EffortLevel {
    Low,
    #[default]
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum WorkspaceAccess {
    #[default]
    ReadOnly,
    ReadWrite,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct WorkspaceGrant {
    pub path: PathBuf,
    #[serde(default)]
    pub access: WorkspaceAccess,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AgentConfig {
    pub max_steps: usize,
    pub effort: EffortLevel,
    pub additional_workspaces: Vec<WorkspaceGrant>,
}

//Default implementation for AgentConfig
impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_steps: 15,
            effort: EffortLevel::default(),
            additional_workspaces: Vec::new(),
        }
    }
}
