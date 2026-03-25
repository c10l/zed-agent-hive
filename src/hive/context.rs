//! Context Service
//! 
//! Context file management for features

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use chrono::Utc;

use crate::utils::{context_dir, context_file_path};

/// Service for managing context files
pub struct ContextService {
    workspace_root: PathBuf,
}

impl ContextService {
    /// Create a new ContextService
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            workspace_root: workspace_root.into(),
        }
    }

    /// Write a context file
    pub fn write(&self, feature_name: &str, name: &str, content: &str) -> Result<ContextFile> {
        // Ensure context directory exists
        let context_path = context_dir(&self.workspace_root, feature_name);
        fs::create_dir_all(&context_path)
            .with_context(|| format!("Failed to create context directory: {:?}", context_path))?;

        // Write file
        let file_path = context_file_path(&self.workspace_root, feature_name, name);
        fs::write(&file_path, content)
            .with_context(|| format!("Failed to write context file: {:?}", file_path))?;

        Ok(ContextFile {
            name: name.to_string(),
            path: file_path.to_string_lossy().to_string(),
            created_at: Utc::now(),
        })
    }

    /// Read a context file
    pub fn read(&self, feature_name: &str, name: &str) -> Result<Option<String>> {
        let file_path = context_file_path(&self.workspace_root, feature_name, name);
        
        if !file_path.exists() {
            return Ok(None);
        }

        let content = fs::read_to_string(&file_path)
            .with_context(|| format!("Failed to read context file: {:?}", file_path))?;

        Ok(Some(content))
    }

    /// List all context files for a feature
    pub fn list(&self, feature_name: &str) -> Result<Vec<ContextFileInfo>> {
        let context_path = context_dir(&self.workspace_root, feature_name);
        
        if !context_path.exists() {
            return Ok(vec![]);
        }

        let mut files = Vec::new();
        for entry in fs::read_dir(&context_path)
            .with_context(|| format!("Failed to read context directory: {:?}", context_path))?
        {
            let entry = entry?;
            let path = entry.path();
            
            if path.extension().map(|e| e == "md").unwrap_or(false) {
                let name = path.file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();

                let metadata = entry.metadata().ok();
                let chars = fs::read_to_string(&path).unwrap_or_default().len();

                files.push(ContextFileInfo {
                    name,
                    chars,
                    updated_at: metadata.and_then(|m| m.modified().ok())
                        .map(|t| {
                            chrono::DateTime::<Utc>::from(t).to_rfc3339()
                        }),
                });
            }
        }

        // Sort by name
        files.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(files)
    }

    /// Delete a context file
    #[allow(dead_code)]
    pub fn delete(&self, feature_name: &str, name: &str) -> Result<()> {
        let file_path = context_file_path(&self.workspace_root, feature_name, name);
        
        if file_path.exists() {
            fs::remove_file(&file_path)
                .with_context(|| format!("Failed to delete context file: {:?}", file_path))?;
        }

        Ok(())
    }
}

/// Context file metadata
#[derive(Debug)]
pub struct ContextFile {
    pub name: String,
    pub path: String,
    pub created_at: chrono::DateTime<Utc>,
}

/// Context file info for listing
#[derive(Debug, serde::Serialize)]
pub struct ContextFileInfo {
    pub name: String,
    pub chars: usize,
    pub updated_at: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use crate::hive::FeatureService;

    #[test]
    fn test_context_write_and_read() {
        let dir = tempdir().unwrap();
        let feature_service = FeatureService::new(dir.path());
        let context_service = ContextService::new(dir.path());

        feature_service.create("test-feature", None).unwrap();

        let content = "# Overview\n\nThis is the context.";
        context_service.write("test-feature", "overview", content).unwrap();

        let read = context_service.read("test-feature", "overview").unwrap().unwrap();
        assert!(read.contains("Overview"));

        let list = context_service.list("test-feature").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "overview");
    }
}
