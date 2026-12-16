#[derive(Debug, thiserror::Error)]
pub enum LtnError {
    #[error("Config error: {0}")]
    Config(String),
    #[error("LLM error: {0}")]
    Llm(String),
    #[error("Tool '{tool}' failed: {message}")]
    Tool { tool: String, message: String },
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Policy denied: {0}")]
    PolicyDenied(String),
    #[error("Budget exceeded: {0}")]
    BudgetExceeded(String),
}

pub type Result<T> = std::result::Result<T, LtnError>;
