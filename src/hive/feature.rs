//! Feature Service
//! 
//! CRUD operations for Hive features

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::Utc;

use super::types::{Feature, FeatureStatus};

/// Service for managing Hive features
pub struct FeatureService {
    hive_dir: PathBuf,
}

impl FeatureService {
    /// Create a new FeatureService
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        let workspace_root = workspace_root.into();
        Self {
            hive_dir: workspace_root.join(".hive"),
        }
    }

    /// Get the features directory path
    fn features_dir(&self) -> PathBuf {
        self.hive_dir.join("features")
    }

    /// Get a specific feature directory
    fn feature_dir(&self, name: &str) -> PathBuf {
        self.features_dir().join(name)
    }

    /// Get the feature.json path
    fn feature_json_path(&self, name: &str) -> PathBuf {
        self.feature_dir(name).join("feature.json")
    }

    /// Check if a feature exists
    pub fn exists(&self, name: &str) -> bool {
        self.feature_json_path(name).exists()
    }

    /// Create a new feature
    pub fn create(&self, name: &str, ticket: Option<&str>) -> Result<Feature> {
        // Validate name
        if name.is_empty() {
            anyhow::bail!("Feature name cannot be empty");
        }
        if name.contains('/') || name.contains('\\') || name.contains(' ') {
            anyhow::bail!("Feature name cannot contain slashes or spaces");
        }

        // Check if already exists
        if self.exists(name) {
            anyhow::bail!("Feature '{}' already exists", name);
        }

        // Create feature
        let feature = Feature::new(name.to_string(), ticket.map(|s| s.to_string()));

        // Create directory structure
        let feature_dir = self.feature_dir(name);
        fs::create_dir_all(&feature_dir)
            .with_context(|| format!("Failed to create feature directory: {:?}", feature_dir))?;

        // Create subdirectories
        fs::create_dir_all(feature_dir.join("tasks"))
            .with_context(|| "Failed to create tasks directory")?;
        fs::create_dir_all(feature_dir.join("context"))
            .with_context(|| "Failed to create context directory")?;
        fs::create_dir_all(feature_dir.join("comments"))
            .with_context(|| "Failed to create comments directory")?;

        // Write feature.json
        let json_path = self.feature_json_path(name);
        let json = serde_json::to_string_pretty(&feature)
            .with_context(|| "Failed to serialize feature")?;
        fs::write(&json_path, json)
            .with_context(|| format!("Failed to write feature.json: {:?}", json_path))?;

        // Create empty plan.md
        let plan_path = feature_dir.join("plan.md");
        fs::write(&plan_path, "# Feature Plan\n\n## Overview\n\n## Tasks\n\n")
            .with_context(|| "Failed to create plan.md")?;

        Ok(feature)
    }

    /// Get a feature by name
    pub fn get(&self, name: &str) -> Result<Option<Feature>> {
        let path = self.feature_json_path(name);
        if !path.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read feature.json: {:?}", path))?;
        let feature: Feature = serde_json::from_str(&content)
            .with_context(|| "Failed to parse feature.json")?;

        Ok(Some(feature))
    }

    /// List all features
    pub fn list(&self) -> Result<Vec<Feature>> {
        let features_dir = self.features_dir();
        if !features_dir.exists() {
            return Ok(vec![]);
        }

        let mut features = Vec::new();
        for entry in fs::read_dir(&features_dir)
            .with_context(|| format!("Failed to read features directory: {:?}", features_dir))?
        {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }

            let name = entry.file_name().to_string_lossy().to_string();
            if let Some(feature) = self.get(&name)? {
                features.push(feature);
            }
        }

        // Sort by creation date
        features.sort_by(|a, b| a.created_at.cmp(&b.created_at));

        Ok(features)
    }

    /// Update feature status
    pub fn update_status(&self, name: &str, status: FeatureStatus) -> Result<Feature> {
        let mut feature = self.get(name)?
            .ok_or_else(|| anyhow::anyhow!("Feature '{}' not found", name))?;

        feature.status = status;
        feature.updated_at = Some(Utc::now());

        // Write updated feature.json
        let json_path = self.feature_json_path(name);
        let json = serde_json::to_string_pretty(&feature)
            .with_context(|| "Failed to serialize feature")?;
        fs::write(&json_path, json)
            .with_context(|| "Failed to write feature.json")?;

        Ok(feature)
    }

    /// Mark feature as completed
    pub fn complete(&self, name: &str) -> Result<Feature> {
        self.update_status(name, FeatureStatus::Completed)
    }

    /// Delete a feature (use with caution)
    #[allow(dead_code)]
    pub fn delete(&self, name: &str) -> Result<()> {
        let feature_dir = self.feature_dir(name);
        if feature_dir.exists() {
            fs::remove_dir_all(&feature_dir)
                .with_context(|| format!("Failed to delete feature directory: {:?}", feature_dir))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_create_feature() {
        let dir = tempdir().unwrap();
        let service = FeatureService::new(dir.path());

        let feature = service.create("test-feature", Some("TICKET-123")).unwrap();
        assert_eq!(feature.name, "test-feature");
        assert_eq!(feature.ticket, Some("TICKET-123".to_string()));
        assert_eq!(feature.status, FeatureStatus::Planning);

        // Check directory structure
        assert!(service.exists("test-feature"));
        assert!(dir.path().join(".hive/features/test-feature/plan.md").exists());
    }

    #[test]
    fn test_list_features() {
        let dir = tempdir().unwrap();
        let service = FeatureService::new(dir.path());

        service.create("feature-a", None).unwrap();
        service.create("feature-b", None).unwrap();

        let features = service.list().unwrap();
        assert_eq!(features.len(), 2);
    }

    #[test]
    fn test_update_status() {
        let dir = tempdir().unwrap();
        let service = FeatureService::new(dir.path());

        service.create("test-feature", None).unwrap();
        let updated = service.update_status("test-feature", FeatureStatus::Approved).unwrap();
        assert_eq!(updated.status, FeatureStatus::Approved);
        assert!(updated.updated_at.is_some());
    }
}
