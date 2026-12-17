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

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    #[test]
    fn prefers_ltn_md_over_agents_and_claude_md() {
        let temp = TempDir::new().expect("create temp dir");
        std::fs::create_dir(temp.path().join(".git")).expect("create .git dir");
        std::fs::write(temp.path().join("LTN.md"), "Use LTN rules").expect("write LTN.md");
        std::fs::write(temp.path().join("AGENTS.md"), "Use AGENTS rules").expect("write AGENTS.md");
        std::fs::write(temp.path().join("CLAUDE.md"), "Use CLAUDE rules").expect("write CLAUDE.md");

        let loaded = ProjectInstructions::load(temp.path()).expect("load instructions");

        assert_eq!(loaded.files.len(), 1);
        assert_eq!(loaded.files[0].path, temp.path().join("LTN.md"));
        assert_eq!(loaded.files[0].content, "Use LTN rules");
    }

    #[test]
    fn loads_from_parent_repo_root_and_falls_back_to_claude_md() {
        let temp = TempDir::new().expect("create temp dir");
        std::fs::create_dir(temp.path().join(".git")).expect("create .git dir");
        std::fs::write(temp.path().join("CLAUDE.md"), "Root Claude rule").expect("write CLAUDE.md");

        let sub = temp.path().join("crates").join("sub");
        std::fs::create_dir_all(&sub).expect("create subdir");
        std::fs::write(sub.join("AGENTS.md"), "Subdir Agents rule")
            .expect("write subdir AGENTS.md");

        let loaded = ProjectInstructions::load(&sub).expect("load nested instructions");

        assert_eq!(loaded.files.len(), 2);
        assert_eq!(loaded.files[0].path, temp.path().join("CLAUDE.md"));
        assert_eq!(loaded.files[1].path, sub.join("AGENTS.md"));

        let prompt = loaded.render_for_prompt().expect("render prompt");
        assert!(prompt.contains("Root Claude rule"));
        assert!(prompt.contains("Subdir Agents rule"));
        assert!(prompt.find("Root Claude rule") < prompt.find("Subdir Agents rule"));
    }
}
