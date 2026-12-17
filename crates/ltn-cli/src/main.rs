use anyhow::Context;
use ltn_core::{AppConfig, ProjectInstructions, agent_version};

fn main() -> anyhow::Result<()> {
    let cwd = std::env::current_dir().context("Failed to determine current directory")?;
    let config = AppConfig::load(&cwd).context("Failed to load configuration")?;
    let instructions =
        ProjectInstructions::load(&cwd).context("Failed to load project instructions")?;

    println!("LTN Agent ({}) ready!", agent_version());
    println!("Model: {} ({})", config.llm.model, config.llm.base_url);
    println!(
        "Effort: {:?} | Max steps: {} | Instruction files: {}",
        config.agent.effort,
        config.agent.max_steps,
        instructions.files.len()
    );

    Ok(())
}
