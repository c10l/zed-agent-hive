//! Merge Service
//! 
//! Branch merging for completed tasks

use std::path::PathBuf;

use anyhow::{Context, Result};

use super::worktree::WorktreeService;

/// Merge strategy
#[derive(Debug, Clone, Copy)]
pub enum MergeStrategy {
    Merge,
    Squash,
    Rebase,
}

impl std::fmt::Display for MergeStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Merge => write!(f, "merge"),
            Self::Squash => write!(f, "squash"),
            Self::Rebase => write!(f, "rebase"),
        }
    }
}

impl std::str::FromStr for MergeStrategy {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "merge" => Ok(Self::Merge),
            "squash" => Ok(Self::Squash),
            "rebase" => Ok(Self::Rebase),
            _ => anyhow::bail!("Invalid merge strategy: {}", s),
        }
    }
}

/// Service for merging task branches
pub struct MergeService {
    workspace_root: PathBuf,
    worktree_service: WorktreeService,
}

impl MergeService {
    /// Create a new MergeService
    pub fn new(workspace_root: impl Into<PathBuf>, hive_dir: impl Into<PathBuf>) -> Self {
        let workspace_root = workspace_root.into();
        let hive_dir = hive_dir.into();
        Self {
            worktree_service: WorktreeService::new(workspace_root.clone(), hive_dir),
            workspace_root,
        }
    }

    /// Merge a task branch into the current branch
    pub fn merge(
        &self,
        feature: &str,
        task: &str,
        strategy: MergeStrategy,
        message: Option<&str>,
    ) -> Result<MergeResult> {
        let branch_name = WorktreeService::branch_name(feature, task);
        let worktree_path = self.worktree_service.worktree_path(feature, task);

        // Verify worktree exists
        if !worktree_path.exists() {
            anyhow::bail!("Worktree not found for task: {}", task);
        }

        // Run the appropriate merge command
        let result = match strategy {
            MergeStrategy::Merge => self.do_merge(&branch_name, message)?,
            MergeStrategy::Squash => self.do_squash(&branch_name, message)?,
            MergeStrategy::Rebase => self.do_rebase(&branch_name)?,
        };

        // Cleanup worktree after successful merge
        self.worktree_service.discard(feature, task)?;

        Ok(result)
    }

    /// Perform a regular merge
    fn do_merge(&self, branch: &str, message: Option<&str>) -> Result<MergeResult> {
        let mut cmd = std::process::Command::new("git");
        cmd.args(["merge", branch, "--no-ff"]);
        
        if let Some(msg) = message {
            cmd.args(["-m", msg]);
        }

        let status = cmd
            .current_dir(&self.workspace_root)
            .status()
            .with_context(|| "Failed to run git merge")?;

        if !status.success() {
            // Abort the merge
            let _ = std::process::Command::new("git")
                .args(["merge", "--abort"])
                .current_dir(&self.workspace_root)
                .status();
            anyhow::bail!("Merge failed for branch: {}", branch);
        }

        Ok(MergeResult {
            strategy: MergeStrategy::Merge,
            branch: branch.to_string(),
            success: true,
        })
    }

    /// Perform a squash merge
    fn do_squash(&self, branch: &str, message: Option<&str>) -> Result<MergeResult> {
        // Squash merge
        let status = std::process::Command::new("git")
            .args(["merge", "--squash", branch])
            .current_dir(&self.workspace_root)
            .status()
            .with_context(|| "Failed to run git merge --squash")?;

        if !status.success() {
            anyhow::bail!("Squash merge failed for branch: {}", branch);
        }

        // Commit the squashed changes
        let commit_message = message.unwrap_or(&format!("Squash merge: {}", branch));
        let status = std::process::Command::new("git")
            .args(["commit", "-m", commit_message])
            .current_dir(&self.workspace_root)
            .status()
            .with_context(|| "Failed to commit squashed changes")?;

        if !status.success() {
            anyhow::bail!("Failed to commit squashed changes");
        }

        Ok(MergeResult {
            strategy: MergeStrategy::Squash,
            branch: branch.to_string(),
            success: true,
        })
    }

    /// Perform a rebase (not recommended for shared branches)
    fn do_rebase(&self, branch: &str) -> Result<MergeResult> {
        // Note: This is a simplified rebase - it merges the branch
        // A true rebase would require more complex handling
        let status = std::process::Command::new("git")
            .args(["merge", branch, "--ff-only"])
            .current_dir(&self.workspace_root)
            .status()
            .with_context(|| "Failed to run git merge --ff-only")?;

        if !status.success() {
            anyhow::bail!("Fast-forward merge failed (branch may have diverged): {}", branch);
        }

        Ok(MergeResult {
            strategy: MergeStrategy::Rebase,
            branch: branch.to_string(),
            success: true,
        })
    }
}

/// Result of a merge operation
#[derive(Debug, serde::Serialize)]
pub struct MergeResult {
    pub strategy: MergeStrategy,
    pub branch: String,
    pub success: bool,
}
