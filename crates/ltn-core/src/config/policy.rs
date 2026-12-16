use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct PolicyConfig {
    pub allow: Vec<String>,
    pub ask: Vec<String>,
    pub deny: Vec<String>,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            allow: vec!["Read(*)".to_string()],
            ask: vec!["Shell(git push *)".to_string()],
            deny: vec!["Read(.env*)".to_string(), "Read(**/.env*)".to_string()],
        }
    }
}
