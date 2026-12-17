// Find the instructions/rule file like Agent.md/LTN.md,... and add it into system prompt
use std::path::{Path, PathBuf};

use crate::error::Result;

const CANDIDATE_FILENAMES: [&str; 3] = ["LTN.md", "AGENTS.md", "CLAUDE.md"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionFile {
    pub path: PathBuf,
    pub content: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectInstructions {
    pub files: Vec<InstructionFile>,
}

impl ProjectInstructions {
    // Quét từ cwd ngược lên tới root repo (dừng sau mục chứa .git)
    // Độ ưu tiên: LTN.md > AGENTS.md > CLAUDE.md
    pub fn load(cwd: &Path) -> Result<Self> {
        let mut files = Vec::new();

        for dir in cwd.ancestors() {
            for name in CANDIDATE_FILENAMES {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    let content = std::fs::read_to_string(&candidate)?;
                    if !content.trim().is_empty() {
                        files.push(InstructionFile {
                            path: candidate,
                            content,
                        });
                    }
                    break;
                }
            }

            if dir.join(".git").exists() {
                break;
            }
        }
        // Đảo ngược file ở root repo đứng trước, file ở thư mục con đứng sau
        files.reverse();
        Ok(Self { files })
    }

    pub fn render_for_prompt(&self) -> Option<String> {
        if self.files.is_empty() {
            return None;
        }

        let sections: Vec<String> = self
            .files
            .iter()
            .map(|f| {
                format!(
                    "# Instructions ({})\n{}",
                    f.path.display(),
                    f.content.trim()
                )
            })
            .collect();

        Some(sections.join("\n\n"))
    }
}
