//! Skill Service
//! 
//! Loading skills from various paths

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

/// Skill search paths in order of priority
const SKILL_PATHS: &[&str] = &[
    ".opencode/skills",
    ".claude/skills", 
    ".github/skills",
];

/// Service for loading Hive skills
pub struct SkillService {
    workspace_root: PathBuf,
}

impl SkillService {
    /// Create a new SkillService
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            workspace_root: workspace_root.into(),
        }
    }

    /// Load a skill by name
    /// Searches in .opencode/skills/, .claude/skills/, .github/skills/ in order
    pub fn load(&self, name: &str) -> Result<Option<Skill>> {
        for base_path in SKILL_PATHS {
            let skill_path = self.workspace_root
                .join(base_path)
                .join(name)
                .join("SKILL.md");

            if skill_path.exists() {
                let content = fs::read_to_string(&skill_path)
                    .with_context(|| format!("Failed to read skill file: {:?}", skill_path))?;

                return Ok(Some(Skill {
                    name: name.to_string(),
                    path: skill_path.to_string_lossy().to_string(),
                    content,
                }));
            }
        }

        Ok(None)
    }

    /// List all available skills
    pub fn list(&self) -> Result<Vec<SkillInfo>> {
        let mut skills = Vec::new();

        for base_path in SKILL_PATHS {
            let skills_dir = self.workspace_root.join(base_path);
            
            if !skills_dir.exists() {
                continue;
            }

            for entry in fs::read_dir(&skills_dir)? {
                let entry = entry?;
                if !entry.file_type()?.is_dir() {
                    continue;
                }

                let name = entry.file_name().to_string_lossy().to_string();
                let skill_path = entry.path().join("SKILL.md");

                if skill_path.exists() {
                    skills.push(SkillInfo {
                        name: name.clone(),
                        source: base_path.to_string(),
                        exists: true,
                    });
                }
            }
        }

        // Sort by name
        skills.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(skills)
    }

    /// Check if a skill exists
    pub fn exists(&self, name: &str) -> bool {
        for base_path in SKILL_PATHS {
            let skill_path = self.workspace_root
                .join(base_path)
                .join(name)
                .join("SKILL.md");

            if skill_path.exists() {
                return true;
            }
        }
        false
    }
}

/// Loaded skill
#[derive(Debug)]
pub struct Skill {
    pub name: String,
    pub path: String,
    pub content: String,
}

/// Skill info for listing
#[derive(Debug, serde::Serialize)]
pub struct SkillInfo {
    pub name: String,
    pub source: String,
    pub exists: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_skill_not_found() {
        let dir = tempdir().unwrap();
        let service = SkillService::new(dir.path());

        let skill = service.load("nonexistent").unwrap();
        assert!(skill.is_none());
    }

    #[test]
    fn test_skill_priority() {
        let dir = tempdir().unwrap();
        let service = SkillService::new(dir.path());

        // Create skill in .opencode/skills
        let skill_dir = dir.path().join(".opencode/skills/test-skill");
        fs::create_dir_all(&skill_dir).unwrap();
        fs::write(skill_dir.join("SKILL.md"), "# Test Skill\n\nContent from opencode").unwrap();

        let skill = service.load("test-skill").unwrap().unwrap();
        assert!(skill.content.contains("opencode"));
        assert!(service.exists("test-skill"));
    }

    #[test]
    fn test_list_skills() {
        let dir = tempdir().unwrap();
        let service = SkillService::new(dir.path());

        // Create two skills
        for name in ["skill-a", "skill-b"] {
            let skill_dir = dir.path().join(".claude/skills").join(name);
            fs::create_dir_all(&skill_dir).unwrap();
            fs::write(skill_dir.join("SKILL.md"), format!("# {}", name)).unwrap();
        }

        let skills = service.list().unwrap();
        assert_eq!(skills.len(), 2);
    }
}
