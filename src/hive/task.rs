//! Task Service
//! 
//! Task synchronization and status management

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::Utc;

use super::types::{Task, TaskStatus};
use super::plan::PlanService;
use crate::utils::{task_dir, task_status_path, task_spec_path, tasks_dir};

/// Service for managing Hive tasks
pub struct TaskService {
    workspace_root: PathBuf,
    plan_service: PlanService,
}

impl TaskService {
    /// Create a new TaskService
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        let workspace_root = workspace_root.into();
        Self {
            plan_service: PlanService::new(workspace_root.clone()),
            workspace_root,
        }
    }

    /// Sync tasks from plan.md
    /// Parses ### numbered headers and creates task folders
    pub fn sync(&self, feature_name: &str) -> Result<SyncResult> {
        // Read plan
        let plan = self.plan_service.read(feature_name)?
            .ok_or_else(|| anyhow::anyhow!("No plan found for feature '{}'", feature_name))?;

        // Parse tasks from plan
        let parsed_tasks = PlanService::parse_tasks(&plan);
        
        let tasks_path = tasks_dir(&self.workspace_root, feature_name);
        fs::create_dir_all(&tasks_path)
            .with_context(|| format!("Failed to create tasks directory: {:?}", tasks_path))?;

        let mut created = Vec::new();
        let mut existing = Vec::new();

        for (number, title) in parsed_tasks {
            let folder = PlanService::task_folder_name(number, &title);
            let task_dir = task_dir(&self.workspace_root, feature_name, &folder);
            
            if task_dir.exists() {
                existing.push(folder);
            } else {
                // Create task directory structure
                fs::create_dir_all(&task_dir)
                    .with_context(|| format!("Failed to create task directory: {:?}", task_dir))?;

                // Create status.json
                let task = Task::new(title.clone(), folder.clone());
                let status_path = task_status_path(&self.workspace_root, feature_name, &folder);
                let json = serde_json::to_string_pretty(&task)?;
                fs::write(&status_path, json)?;

                // Create spec.md with task info
                let spec_content = format!(
                    "# Task: {}\n\n## Feature: {}\n\n## Dependencies\n\n_TBD_\n\n## Plan Section\n\n### {}. {}\n\n_Extracted from plan.md_\n\n## Task Type\n\ngreenfield",
                    folder, feature_name, number, title
                );
                let spec_path = task_spec_path(&self.workspace_root, feature_name, &folder);
                fs::write(&spec_path, spec_content)?;

                created.push(folder);
            }
        }

        Ok(SyncResult { created, existing })
    }

    /// Create a manual task (not from plan)
    pub fn create(&self, feature_name: &str, name: &str, order: Option<usize>) -> Result<Task> {
        let tasks_path = tasks_dir(&self.workspace_root, feature_name);
        fs::create_dir_all(&tasks_path)?;

        // Determine folder name
        let folder = if let Some(num) = order {
            format!("{:02}-{}", num, name.to_lowercase().replace(' ', "-"))
        } else {
            // Find next available number
            let existing = self.list(feature_name)?;
            let next_num = existing.iter()
                .filter_map(|t| t.folder.split('-').next().and_then(|s| s.parse::<usize>().ok()))
                .max()
                .unwrap_or(0) + 1;
            format!("{:02}-{}", next_num, name.to_lowercase().replace(' ', "-"))
        };

        let task_dir = task_dir(&self.workspace_root, feature_name, &folder);
        if task_dir.exists() {
            anyhow::bail!("Task '{}' already exists", folder);
        }

        fs::create_dir_all(&task_dir)?;

        // Create task
        let task = Task::new(name.to_string(), folder.clone());
        let status_path = task_status_path(&self.workspace_root, feature_name, &folder);
        let json = serde_json::to_string_pretty(&task)?;
        fs::write(&status_path, json)?;

        // Create spec.md
        let spec_content = format!(
            "# Task: {}\n\n## Feature: {}\n\n## Dependencies\n\n_None_\n\n## Task Type\n\nmanual",
            folder, feature_name
        );
        let spec_path = task_spec_path(&self.workspace_root, feature_name, &folder);
        fs::write(&spec_path, spec_content)?;

        Ok(task)
    }

    /// Update task status or summary
    pub fn update(
        &self,
        feature_name: &str,
        task_folder: &str,
        status: Option<TaskStatus>,
        summary: Option<&str>,
    ) -> Result<Task> {
        let status_path = task_status_path(&self.workspace_root, feature_name, task_folder);
        
        if !status_path.exists() {
            anyhow::bail!("Task '{}' not found in feature '{}'", task_folder, feature_name);
        }

        let content = fs::read_to_string(&status_path)?;
        let mut task: Task = serde_json::from_str(&content)?;

        if let Some(s) = status {
            task.status = s;
        }
        if let Some(s) = summary {
            task.summary = Some(s.to_string());
        }
        task.updated_at = Some(Utc::now());

        let json = serde_json::to_string_pretty(&task)?;
        fs::write(&status_path, json)?;

        Ok(task)
    }

    /// List all tasks for a feature
    pub fn list(&self, feature_name: &str) -> Result<Vec<Task>> {
        let tasks_path = tasks_dir(&self.workspace_root, feature_name);
        if !tasks_path.exists() {
            return Ok(vec![]);
        }

        let mut tasks = Vec::new();
        for entry in fs::read_dir(&tasks_path)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }

            let folder = entry.file_name().to_string_lossy().to_string();
            let status_path = task_status_path(&self.workspace_root, feature_name, &folder);
            
            if status_path.exists() {
                let content = fs::read_to_string(&status_path)?;
                if let Ok(task) = serde_json::from_str::<Task>(&content) {
                    tasks.push(task);
                }
            }
        }

        // Sort by folder name (which includes order number)
        tasks.sort_by(|a, b| a.folder.cmp(&b.folder));

        Ok(tasks)
    }

    /// Get a specific task
    pub fn get(&self, feature_name: &str, task_folder: &str) -> Result<Option<Task>> {
        let status_path = task_status_path(&self.workspace_root, feature_name, task_folder);
        
        if !status_path.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&status_path)?;
        let task: Task = serde_json::from_str(&content)?;
        Ok(Some(task))
    }
}

/// Result of task sync operation
#[derive(Debug)]
pub struct SyncResult {
    pub created: Vec<String>,
    pub existing: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use crate::hive::{FeatureService, PlanService};

    #[test]
    fn test_sync_tasks() {
        let dir = tempdir().unwrap();
        let feature_service = FeatureService::new(dir.path());
        let plan_service = PlanService::new(dir.path());
        let task_service = TaskService::new(dir.path());

        // Create feature and plan
        feature_service.create("test-feature", None).unwrap();
        let plan = "# Plan\n\n## Tasks\n\n### 1. First Task\n\n### 2. Second Task\n";
        plan_service.write("test-feature", plan).unwrap();

        // Sync tasks
        let result = task_service.sync("test-feature").unwrap();
        assert_eq!(result.created.len(), 2);
        assert!(result.created.contains(&"01-first-task".to_string()));
        assert!(result.created.contains(&"02-second-task".to_string()));

        // Verify tasks exist
        let tasks = task_service.list("test-feature").unwrap();
        assert_eq!(tasks.len(), 2);
    }

    #[test]
    fn test_update_task() {
        let dir = tempdir().unwrap();
        let feature_service = FeatureService::new(dir.path());
        let plan_service = PlanService::new(dir.path());
        let task_service = TaskService::new(dir.path());

        feature_service.create("test-feature", None).unwrap();
        let plan = "# Plan\n\n## Tasks\n\n### 1. Test Task\n";
        plan_service.write("test-feature", plan).unwrap();
        task_service.sync("test-feature").unwrap();

        // Update task
        let updated = task_service.update(
            "test-feature",
            "01-test-task",
            Some(TaskStatus::InProgress),
            Some("Working on it"),
        ).unwrap();

        assert_eq!(updated.status, TaskStatus::InProgress);
        assert_eq!(updated.summary, Some("Working on it".to_string()));
    }
}
