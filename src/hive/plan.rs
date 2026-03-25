//! Plan Service
//! 
//! Operations for reading, writing, and approving plans

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::Utc;
use regex::Regex;

use super::types::{FeatureStatus, PlanComments};
use crate::hive::FeatureService;

/// Service for managing Hive plans
pub struct PlanService {
    workspace_root: PathBuf,
    feature_service: FeatureService,
}

impl PlanService {
    /// Create a new PlanService
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        let workspace_root = workspace_root.into();
        Self {
            feature_service: FeatureService::new(workspace_root.clone()),
            workspace_root,
        }
    }

    /// Get the plan.md path for a feature
    fn plan_path(&self, feature_name: &str) -> PathBuf {
        self.workspace_root
            .join(".hive")
            .join("features")
            .join(feature_name)
            .join("plan.md")
    }

    /// Get the comments path for a feature
    fn comments_path(&self, feature_name: &str) -> PathBuf {
        self.workspace_root
            .join(".hive")
            .join("features")
            .join(feature_name)
            .join("comments")
            .join("plan.json")
    }

    /// Read the plan for a feature
    pub fn read(&self, feature_name: &str) -> Result<Option<String>> {
        let path = self.plan_path(feature_name);
        if !path.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read plan.md: {:?}", path))?;

        Ok(Some(content))
    }

    /// Write a plan for a feature
    pub fn write(&self, feature_name: &str, content: &str) -> Result<()> {
        // Verify feature exists
        if !self.feature_service.exists(feature_name) {
            anyhow::bail!("Feature '{}' not found", feature_name);
        }

        // Write plan.md
        let path = self.plan_path(feature_name);
        fs::write(&path, content)
            .with_context(|| format!("Failed to write plan.md: {:?}", path))?;

        // Clear review comments
        let comments_path = self.comments_path(feature_name);
        if comments_path.exists() {
            let empty_comments = PlanComments::default();
            let json = serde_json::to_string_pretty(&empty_comments)?;
            fs::write(&comments_path, json)?;
        }

        Ok(())
    }

    /// Approve the plan for a feature
    pub fn approve(&self, feature_name: &str) -> Result<()> {
        // Verify feature exists and has a plan
        if !self.feature_service.exists(feature_name) {
            anyhow::bail!("Feature '{}' not found", feature_name);
        }

        let plan = self.read(feature_name)?
            .ok_or_else(|| anyhow::anyhow!("No plan found for feature '{}'", feature_name))?;

        if plan.trim().is_empty() {
            anyhow::bail!("Plan is empty");
        }

        // Check for unresolved comments
        let comments = self.read_comments(feature_name)?;
        let unresolved = comments.threads.iter().filter(|t| !t.resolved).count();
        if unresolved > 0 {
            anyhow::bail!("Cannot approve plan: {} unresolved comment(s)", unresolved);
        }

        // Create APPROVED marker file
        let approved_path = self.workspace_root
            .join(".hive")
            .join("features")
            .join(feature_name)
            .join("APPROVED");
        fs::write(&approved_path, Utc::now().to_rfc3339())?;

        // Update feature status
        self.feature_service.update_status(feature_name, FeatureStatus::Approved)?;

        Ok(())
    }

    /// Read comments for a plan
    pub fn read_comments(&self, feature_name: &str) -> Result<PlanComments> {
        let path = self.comments_path(feature_name);
        if !path.exists() {
            return Ok(PlanComments::default());
        }

        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read comments: {:?}", path))?;
        let comments: PlanComments = serde_json::from_str(&content)
            .unwrap_or_else(|_| PlanComments::default());

        Ok(comments)
    }

    /// Parse tasks from plan content
    /// Returns a list of (number, title) tuples
    pub fn parse_tasks(plan_content: &str) -> Vec<(usize, String)> {
        let mut tasks = Vec::new();
        
        // Match ### 1. Title or ### 1 Title
        let re = Regex::new(r"^###\s*(\d+)\.?\s+(.+)$").unwrap();
        
        for line in plan_content.lines() {
            if let Some(caps) = re.captures(line) {
                if let (Some(num), Some(title)) = (caps.get(1), caps.get(2)) {
                    if let Ok(number) = num.as_str().parse::<usize>() {
                        tasks.push((number, title.as_str().trim().to_string()));
                    }
                }
            }
        }

        tasks
    }

    /// Generate a task folder name from task number and title
    pub fn task_folder_name(number: usize, title: &str) -> String {
        // Convert to kebab-case
        let slug = title
            .to_lowercase()
            .replace(|c: char| !c.is_alphanumeric() && c != '-' && c != '_', "-")
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");

        format!("{:02}-{}", number, slug)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_write_and_read_plan() {
        let dir = tempdir().unwrap();
        let feature_service = FeatureService::new(dir.path());
        let plan_service = PlanService::new(dir.path());

        feature_service.create("test-feature", None).unwrap();

        let plan = "# Test Plan\n\n## Overview\n\nTest overview\n\n## Tasks\n\n### 1. First Task\n";
        plan_service.write("test-feature", plan).unwrap();

        let read = plan_service.read("test-feature").unwrap().unwrap();
        assert!(read.contains("First Task"));
    }

    #[test]
    fn test_parse_tasks() {
        let plan = r#"
# Plan

## Overview

Test

## Tasks

### 1. Setup Project
Content here

### 2. Add Tests
More content

### 3. Documentation
"#;

        let tasks = PlanService::parse_tasks(plan);
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0], (1, "Setup Project".to_string()));
        assert_eq!(tasks[1], (2, "Add Tests".to_string()));
        assert_eq!(tasks[2], (3, "Documentation".to_string()));
    }

    #[test]
    fn test_task_folder_name() {
        assert_eq!(
            PlanService::task_folder_name(1, "Setup Project"),
            "01-setup-project"
        );
        assert_eq!(
            PlanService::task_folder_name(10, "Add User Authentication!"),
            "10-add-user-authentication"
        );
    }
}
