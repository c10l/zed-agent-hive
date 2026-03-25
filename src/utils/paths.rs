//! Path Utilities
//! 
//! Common path operations for Hive

use std::path::{Path, PathBuf};

/// Find the Hive root directory by walking up from a starting path
pub fn find_hive_root(start: impl AsRef<Path>) -> Option<PathBuf> {
    let mut current = start.as_ref();
    
    loop {
        let hive_dir = current.join(".hive");
        if hive_dir.exists() && hive_dir.is_dir() {
            return Some(current.to_path_buf());
        }
        
        match current.parent() {
            Some(parent) => current = parent,
            None => return None,
        }
    }
}

/// Get the .hive directory path
pub fn hive_dir(workspace_root: impl AsRef<Path>) -> PathBuf {
    workspace_root.as_ref().join(".hive")
}

/// Get the features directory path
pub fn features_dir(workspace_root: impl AsRef<Path>) -> PathBuf {
    hive_dir(workspace_root).join("features")
}

/// Get a specific feature directory path
pub fn feature_dir(workspace_root: impl AsRef<Path>, feature_name: &str) -> PathBuf {
    features_dir(workspace_root).join(feature_name)
}

/// Get the plan.md path for a feature
pub fn plan_path(workspace_root: impl AsRef<Path>, feature_name: &str) -> PathBuf {
    feature_dir(workspace_root, feature_name).join("plan.md")
}

/// Get the feature.json path for a feature
pub fn feature_json_path(workspace_root: impl AsRef<Path>, feature_name: &str) -> PathBuf {
    feature_dir(workspace_root, feature_name).join("feature.json")
}

/// Get the tasks directory for a feature
pub fn tasks_dir(workspace_root: impl AsRef<Path>, feature_name: &str) -> PathBuf {
    feature_dir(workspace_root, feature_name).join("tasks")
}

/// Get a specific task directory
pub fn task_dir(
    workspace_root: impl AsRef<Path>,
    feature_name: &str,
    task_folder: &str,
) -> PathBuf {
    tasks_dir(workspace_root, feature_name).join(task_folder)
}

/// Get the task status.json path
pub fn task_status_path(
    workspace_root: impl AsRef<Path>,
    feature_name: &str,
    task_folder: &str,
) -> PathBuf {
    task_dir(workspace_root, feature_name, task_folder).join("status.json")
}

/// Get the task spec.md path
pub fn task_spec_path(
    workspace_root: impl AsRef<Path>,
    feature_name: &str,
    task_folder: &str,
) -> PathBuf {
    task_dir(workspace_root, feature_name, task_folder).join("spec.md")
}

/// Get the context directory for a feature
pub fn context_dir(workspace_root: impl AsRef<Path>, feature_name: &str) -> PathBuf {
    feature_dir(workspace_root, feature_name).join("context")
}

/// Get a context file path
pub fn context_file_path(
    workspace_root: impl AsRef<Path>,
    feature_name: &str,
    name: &str,
) -> PathBuf {
    context_dir(workspace_root, feature_name).join(format!("{}.md", name))
}

/// Get the worktrees directory
pub fn worktrees_dir(workspace_root: impl AsRef<Path>) -> PathBuf {
    hive_dir(workspace_root).join(".worktrees")
}

/// Get a specific worktree directory
pub fn worktree_dir(
    workspace_root: impl AsRef<Path>,
    feature_name: &str,
    task_folder: &str,
) -> PathBuf {
    worktrees_dir(workspace_root)
        .join(feature_name)
        .join(task_folder)
}

/// Sanitize a name for use in file paths
pub fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_name() {
        assert_eq!(sanitize_name("hello world"), "hello-world");
        assert_eq!(sanitize_name("test/feature"), "test-feature");
        assert_eq!(sanitize_name("My Feature!"), "my-feature");
    }
}
