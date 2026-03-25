//! Worktree Service
//! 
//! Git worktree management for task isolation

use std::path::PathBuf;

use anyhow::{Context, Result};
use git2::{Repository, Signature, BranchType};

use crate::utils::{worktree_dir, worktrees_dir};

/// Service for managing git worktrees
pub struct WorktreeService {
    workspace_root: PathBuf,
    hive_dir: PathBuf,
}

impl WorktreeService {
    /// Create a new WorktreeService
    pub fn new(workspace_root: impl Into<PathBuf>, hive_dir: impl Into<PathBuf>) -> Self {
        Self {
            workspace_root: workspace_root.into(),
            hive_dir: hive_dir.into(),
        }
    }

    /// Get the worktrees directory
    fn worktrees_dir(&self) -> PathBuf {
        self.hive_dir.join(".worktrees")
    }

    /// Get a specific worktree path
    pub fn worktree_path(&self, feature: &str, task: &str) -> PathBuf {
        self.worktrees_dir().join(feature).join(task)
    }

    /// Generate branch name for a task
    pub fn branch_name(feature: &str, task: &str) -> String {
        format!("hive/{}/{}", feature, task)
    }

    /// Check if we're in a git repository
    fn find_repo(&self) -> Result<Repository> {
        Repository::discover(&self.workspace_root)
            .with_context(|| "Not in a git repository")
    }

    /// Create a worktree for a task
    pub fn create(&self, feature: &str, task: &str) -> Result<WorktreeInfo> {
        let repo = self.find_repo()?;
        
        // Get the current HEAD commit
        let head = repo.head()
            .with_context(|| "Failed to get HEAD")?;
        let commit = head.peel_to_commit()
            .with_context(|| "Failed to get HEAD commit")?;

        // Generate branch name
        let branch_name = Self::branch_name(feature, task);

        // Check if branch already exists
        let branch_exists = repo.find_branch(&branch_name, BranchType::Local).is_ok();
        
        let branch = if branch_exists {
            repo.find_branch(&branch_name, BranchType::Local)?
        } else {
            // Create new branch from HEAD
            repo.branch(&branch_name, &commit, false)
                .with_context(|| format!("Failed to create branch: {}", branch_name))?
        };

        // Get worktree path
        let worktree_path = self.worktree_path(feature, task);
        
        // Create worktrees directory if needed
        std::fs::create_dir_all(worktree_path.parent().unwrap())
            .with_context(|| "Failed to create worktrees directory")?;

        // Create the worktree
        // Note: git2 doesn't have a direct worktree_add, so we use the command
        let worktree_path_str = worktree_path.to_string_lossy();
        let status = std::process::Command::new("git")
            .args(["worktree", "add", &worktree_path_str, &branch_name])
            .current_dir(&self.workspace_root)
            .status()
            .with_context(|| "Failed to run git worktree add")?;

        if !status.success() {
            anyhow::bail!("Failed to create worktree at {}", worktree_path_str);
        }

        Ok(WorktreeInfo {
            path: worktree_path.to_string_lossy().to_string(),
            branch: branch_name,
            feature: feature.to_string(),
            task: task.to_string(),
        })
    }

    /// Commit changes in a worktree
    pub fn commit(&self, feature: &str, task: &str, message: &str) -> Result<String> {
        let worktree_path = self.worktree_path(feature, task);
        
        if !worktree_path.exists() {
            anyhow::bail!("Worktree not found: {:?}", worktree_path);
        }

        // Open the worktree repository
        let repo = Repository::open(&worktree_path)
            .with_context(|| "Failed to open worktree repository")?;

        // Stage all changes
        let mut index = repo.index()
            .with_context(|| "Failed to get index")?;
        index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)
            .with_context(|| "Failed to stage changes")?;
        index.write()
            .with_context(|| "Failed to write index")?;

        // Create tree
        let tree_id = index.write_tree()
            .with_context(|| "Failed to write tree")?;
        let tree = repo.find_tree(tree_id)
            .with_context(|| "Failed to find tree")?;

        // Get parent commit
        let parent = repo.head()
            .and_then(|h| h.peel_to_commit())
            .with_context(|| "Failed to get parent commit")?;

        // Create commit
        let sig = Signature::now("Hive Agent", "hive@opencode.ai")
            .with_context(|| "Failed to create signature")?;

        let commit_id = repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            message,
            &tree,
            &[&parent],
        ).with_context(|| "Failed to create commit")?;

        Ok(commit_id.to_string())
    }

    /// Discard a worktree and its branch
    pub fn discard(&self, feature: &str, task: &str) -> Result<()> {
        let worktree_path = self.worktree_path(feature, task);
        let branch_name = Self::branch_name(feature, task);

        // Remove worktree using git command
        let status = std::process::Command::new("git")
            .args(["worktree", "remove", "--force", &worktree_path.to_string_lossy()])
            .current_dir(&self.workspace_root)
            .status();

        // Also try to delete the branch
        let _ = std::process::Command::new("git")
            .args(["branch", "-D", &branch_name])
            .current_dir(&self.workspace_root)
            .status();

        // Also remove directory if it still exists
        if worktree_path.exists() {
            std::fs::remove_dir_all(&worktree_path)?;
        }

        if let Ok(s) = status {
            if !s.success() {
                log::warn!("git worktree remove returned non-zero, but continuing cleanup");
            }
        }

        Ok(())
    }

    /// List all worktrees for a feature (or all features)
    pub fn list(&self, feature: Option<&str>) -> Result<Vec<WorktreeInfo>> {
        let worktrees_base = self.worktrees_dir();
        
        if !worktrees_base.exists() {
            return Ok(vec![]);
        }

        let mut worktrees = Vec::new();

        let feature_dirs: Vec<PathBuf> = if let Some(f) = feature {
            vec![worktrees_base.join(f)]
        } else {
            std::fs::read_dir(&worktrees_base)?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_dir())
                .collect()
        };

        for feature_dir in feature_dirs {
            let feature_name = feature_dir.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();

            if !feature_dir.exists() {
                continue;
            }

            for entry in std::fs::read_dir(&feature_dir)? {
                let entry = entry?;
                let task_path = entry.path();
                
                if !task_path.is_dir() {
                    continue;
                }

                let task_name = entry.file_name().to_string_lossy().to_string();
                
                // Verify it's actually a worktree (has .git file)
                if task_path.join(".git").exists() {
                    worktrees.push(WorktreeInfo {
                        path: task_path.to_string_lossy().to_string(),
                        branch: Self::branch_name(&feature_name, &task_name),
                        feature: feature_name.clone(),
                        task: task_name,
                    });
                }
            }
        }

        Ok(worktrees)
    }

    /// Check if a worktree exists
    pub fn exists(&self, feature: &str, task: &str) -> bool {
        self.worktree_path(feature, task).exists()
    }
}

/// Worktree information
#[derive(Debug, Clone, serde::Serialize)]
pub struct WorktreeInfo {
    pub path: String,
    pub branch: String,
    pub feature: String,
    pub task: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn init_test_repo(dir: &std::path::Path) -> Repository {
        let repo = Repository::init(dir).unwrap();
        
        // Create initial commit
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        let tree_id = {
            let mut index = repo.index().unwrap();
            index.write_tree().unwrap()
        };
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[]).unwrap();
        
        repo
    }

    #[test]
    fn test_branch_name() {
        assert_eq!(
            WorktreeService::branch_name("my-feature", "01-setup"),
            "hive/my-feature/01-setup"
        );
    }

    #[test]
    fn test_list_empty() {
        let dir = tempdir().unwrap();
        init_test_repo(dir.path());
        
        let service = WorktreeService::new(dir.path(), dir.path().join(".hive"));
        let worktrees = service.list(None).unwrap();
        assert!(worktrees.is_empty());
    }
}
