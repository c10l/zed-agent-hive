//! Status Service
//! 
//! Comprehensive feature status reporting

use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use super::feature::FeatureService;
use super::plan::PlanService;
use super::task::TaskService;
use super::types::{Feature, FeatureStatus, Task, TaskStatus};

/// Service for getting Hive status
pub struct StatusService {
    workspace_root: PathBuf,
    feature_service: FeatureService,
    plan_service: PlanService,
    task_service: TaskService,
}

impl StatusService {
    /// Create a new StatusService
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        let workspace_root = workspace_root.into();
        Self {
            feature_service: FeatureService::new(workspace_root.clone()),
            plan_service: PlanService::new(workspace_root.clone()),
            task_service: TaskService::new(workspace_root.clone()),
            workspace_root,
        }
    }

    /// Get status of a specific feature or the active feature
    pub fn get(&self, feature_name: Option<&str>) -> Result<FeatureStatusInfo> {
        // Find feature
        let feature = match feature_name {
            Some(name) => self.feature_service.get(name)?
                .ok_or_else(|| anyhow::anyhow!("Feature '{}' not found", name))?,
            None => self.get_active_feature()?
                .ok_or_else(|| anyhow::anyhow!("No active feature found"))?,
        };

        // Get plan info
        let plan = self.plan_service.read(&feature.name)?;
        let plan_info = PlanInfo {
            exists: plan.is_some(),
            approved: self.is_plan_approved(&feature.name),
        };

        // Get tasks
        let tasks = self.task_service.list(&feature.name)?;
        let task_stats = TaskStats::from_tasks(&tasks);

        // Get context files
        let context_files = self.list_context_files(&feature.name)?;

        Ok(FeatureStatusInfo {
            feature: FeatureInfo::from(feature),
            plan: plan_info,
            task_stats,
            tasks: tasks.into_iter().map(TaskInfo::from).collect(),
            context_files,
        })
    }

    /// List all features with summary
    pub fn list_all(&self) -> Result<Vec<FeatureSummary>> {
        let features = self.feature_service.list()?;
        let mut summaries = Vec::new();

        for feature in features {
            let tasks = self.task_service.list(&feature.name)?;
            let done = tasks.iter().filter(|t| t.status == TaskStatus::Done).count();
            
            summaries.push(FeatureSummary {
                name: feature.name,
                status: feature.status.to_string(),
                total_tasks: tasks.len(),
                done_tasks: done,
                ticket: feature.ticket,
            });
        }

        Ok(summaries)
    }

    /// Get the active feature (from .hive/active-feature file)
    fn get_active_feature(&self) -> Result<Option<Feature>> {
        let active_path = self.workspace_root.join(".hive").join("active-feature");
        if !active_path.exists() {
            // Return first planning/executing feature if no active marker
            let features = self.feature_service.list()?;
            for feature in features {
                if feature.status == FeatureStatus::Planning || feature.status == FeatureStatus::Executing {
                    return Ok(Some(feature));
                }
            }
            return Ok(None);
        }

        let name = std::fs::read_to_string(&active_path)?.trim().to_string();
        self.feature_service.get(&name)
    }

    /// Check if plan is approved
    fn is_plan_approved(&self, feature_name: &str) -> bool {
        self.workspace_root
            .join(".hive")
            .join("features")
            .join(feature_name)
            .join("APPROVED")
            .exists()
    }

    /// List context files for a feature
    fn list_context_files(&self, feature_name: &str) -> Result<Vec<String>> {
        let context_dir = self.workspace_root
            .join(".hive")
            .join("features")
            .join(feature_name)
            .join("context");

        if !context_dir.exists() {
            return Ok(vec![]);
        }

        let mut files = Vec::new();
        for entry in std::fs::read_dir(&context_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".md") {
                    files.push(name.trim_end_matches(".md").to_string());
                }
            }
        }

        Ok(files)
    }
}

// ============================================================================
// Status Types
// ============================================================================

/// Full feature status information
#[derive(Debug, Serialize, Deserialize)]
pub struct FeatureStatusInfo {
    pub feature: FeatureInfo,
    pub plan: PlanInfo,
    pub task_stats: TaskStats,
    pub tasks: Vec<TaskInfo>,
    pub context_files: Vec<String>,
}

/// Feature info for status
#[derive(Debug, Serialize, Deserialize)]
pub struct FeatureInfo {
    pub name: String,
    pub status: String,
    pub ticket: Option<String>,
    pub created_at: String,
}

impl From<Feature> for FeatureInfo {
    fn from(f: Feature) -> Self {
        Self {
            name: f.name,
            status: f.status.to_string(),
            ticket: f.ticket,
            created_at: f.created_at.to_rfc3339(),
        }
    }
}

/// Plan info for status
#[derive(Debug, Serialize, Deserialize)]
pub struct PlanInfo {
    pub exists: bool,
    pub approved: bool,
}

/// Task statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct TaskStats {
    pub total: usize,
    pub pending: usize,
    pub in_progress: usize,
    pub done: usize,
    pub blocked: usize,
    pub failed: usize,
}

impl TaskStats {
    fn from_tasks(tasks: &[Task]) -> Self {
        Self {
            total: tasks.len(),
            pending: tasks.iter().filter(|t| t.status == TaskStatus::Pending).count(),
            in_progress: tasks.iter().filter(|t| t.status == TaskStatus::InProgress).count(),
            done: tasks.iter().filter(|t| t.status == TaskStatus::Done).count(),
            blocked: tasks.iter().filter(|t| t.status == TaskStatus::Blocked).count(),
            failed: tasks.iter().filter(|t| t.status == TaskStatus::Failed).count(),
        }
    }
}

/// Task info for status
#[derive(Debug, Serialize, Deserialize)]
pub struct TaskInfo {
    pub folder: String,
    pub name: String,
    pub status: String,
    pub summary: Option<String>,
}

impl From<Task> for TaskInfo {
    fn from(t: Task) -> Self {
        Self {
            folder: t.folder,
            name: t.name,
            status: t.status.to_string(),
            summary: t.summary,
        }
    }
}

/// Feature summary for list
#[derive(Debug, Serialize, Deserialize)]
pub struct FeatureSummary {
    pub name: String,
    pub status: String,
    pub total_tasks: usize,
    pub done_tasks: usize,
    pub ticket: Option<String>,
}
