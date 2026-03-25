//! Agent Hive Zed Extension
//! 
//! Plan-first AI development workflow for Zed.

pub mod hive;
pub mod mcp;
pub mod mcp_server;
pub mod tools;
pub mod utils;

use std::path::PathBuf;
use zed_extension_api::{self as zed, Result};

use crate::hive::{FeatureService, PlanService, TaskService, StatusService};

struct AgentHiveExtension;

impl zed::Extension for AgentHiveExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &zed::ContextServerId,
        _project: &zed::Project,
    ) -> Result<zed::Command> {
        // Return the MCP server binary path
        // For development, we use a placeholder
        Ok(zed::Command {
            command: "agent-hive-mcp".to_string(),
            args: vec![],
            env: Default::default(),
        })
    }

    fn run_slash_command(
        &self,
        command: zed::SlashCommand,
        args: Vec<String>,
        worktree: Option<&zed::Worktree>,
    ) -> Result<zed::SlashCommandOutput> {
        // Get workspace root from worktree
        let workspace_root = worktree
            .map(|w| PathBuf::from(w.root_path()))
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));

        match command.name.as_str() {
            "hive-status" => self.handle_hive_status(&workspace_root, args),
            "hive-feature" => self.handle_hive_feature(&workspace_root, args),
            "hive-plan" => self.handle_hive_plan(&workspace_root, args),
            "hive-task" => self.handle_hive_task(&workspace_root, args),
            _ => Err(format!("Unknown slash command: {}", command.name).into()),
        }
    }

    fn complete_slash_command_argument(
        &self,
        command: zed::SlashCommand,
        _args: Vec<String>,
    ) -> Result<Vec<zed::SlashCommandArgumentCompletion>> {
        match command.name.as_str() {
            "hive-plan" => Ok(vec![
                zed::SlashCommandArgumentCompletion {
                    label: "read".to_string(),
                    new_text: "read".to_string(),
                    run_command: true,
                },
                zed::SlashCommandArgumentCompletion {
                    label: "approve".to_string(),
                    new_text: "approve".to_string(),
                    run_command: true,
                },
            ]),
            "hive-task" => Ok(vec![
                zed::SlashCommandArgumentCompletion {
                    label: "list".to_string(),
                    new_text: "list".to_string(),
                    run_command: true,
                },
                zed::SlashCommandArgumentCompletion {
                    label: "start <task>".to_string(),
                    new_text: "start ".to_string(),
                    run_command: false,
                },
                zed::SlashCommandArgumentCompletion {
                    label: "complete <task>".to_string(),
                    new_text: "complete ".to_string(),
                    run_command: false,
                },
                zed::SlashCommandArgumentCompletion {
                    label: "sync".to_string(),
                    new_text: "sync".to_string(),
                    run_command: true,
                },
            ]),
            _ => Ok(vec![]),
        }
    }
}

impl AgentHiveExtension {
    fn handle_hive_status(&self, workspace_root: &PathBuf, _args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        let status_service = StatusService::new(workspace_root);
        
        match status_service.list_all() {
            Ok(features) if features.is_empty() => {
                let text = "Hive Status: No features found.\n\nUse /hive-feature <name> to create a new feature.".to_string();
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            Ok(features) => {
                let mut text = String::from("## Hive Features\n\n");
                for f in features {
                    text.push_str(&format!(
                        "- **{}** ({}) - {}/{} tasks done",
                        f.name, f.status, f.done_tasks, f.total_tasks
                    ));
                    if let Some(ticket) = f.ticket {
                        text.push_str(&format!(" [{}]", ticket));
                    }
                    text.push('\n');
                }
                text.push_str("\nUse /hive-task list to see tasks for the active feature.");
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            Err(e) => {
                let text = format!("Error getting status: {}", e);
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
        }
    }

    fn handle_hive_feature(&self, workspace_root: &PathBuf, args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        if args.is_empty() {
            return Err("Usage: /hive-feature <name> [ticket]".into());
        }
        
        let name = &args[0];
        let ticket = args.get(1).map(|s| s.as_str());

        let feature_service = FeatureService::new(workspace_root);
        
        match feature_service.create(name, ticket) {
            Ok(feature) => {
                let text = format!(
                    "Feature '{}' created with status '{}'.\n\n\
                     Next steps:\n\
                     1. Use the Hive MCP tools to write a plan\n\
                     2. Open .hive/features/{}/plan.md to review\n\
                     3. Use /hive-plan approve when ready",
                    feature.name, feature.status, feature.name
                );
                Ok(zed::SlashCommandOutput {
                    text,
                    sections: vec![zed::SlashCommandOutputSection {
                        range: (0..15).into(),
                        label: format!("Feature: {}", feature.name),
                    }],
                })
            }
            Err(e) => {
                Err(format!("Failed to create feature: {}", e).into())
            }
        }
    }

    fn handle_hive_plan(&self, workspace_root: &PathBuf, args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        if args.is_empty() {
            return Err("Usage: /hive-plan <read|approve>".into());
        }
        
        let action = &args[0];
        let status_service = StatusService::new(workspace_root);
        let plan_service = PlanService::new(workspace_root);
        
        // Get active feature
        let feature = status_service.get(None)
            .map_err(|e| format!("Failed to get active feature: {}", e))?;
        
        match action.as_str() {
            "read" => {
                match &feature {
                    Some(info) => {
                        match plan_service.read(&info.feature.name) {
                            Ok(Some(plan)) => Ok(zed::SlashCommandOutput {
                                text: plan,
                                sections: vec![],
                            }),
                            Ok(None) => {
                                let text = format!("No plan found for feature '{}'.\n\nUse the Hive MCP tools to write a plan.", info.feature.name);
                                Ok(zed::SlashCommandOutput { text, sections: vec![] })
                            }
                            Err(e) => Err(format!("Failed to read plan: {}", e).into()),
                        }
                    }
                    None => {
                        let text = "No active feature found.\n\nUse /hive-feature <name> to create one first.".to_string();
                        Ok(zed::SlashCommandOutput { text, sections: vec![] })
                    }
                }
            }
            "approve" => {
                match &feature {
                    Some(info) => {
                        match plan_service.approve(&info.feature.name) {
                            Ok(()) => {
                                let text = format!(
                                    "Plan approved for '{}'.\n\n\
                                     Next steps:\n\
                                     1. Use the Hive MCP tools to sync tasks (hive_tasks_sync)\n\
                                     2. Start tasks with the worktree tools",
                                    info.feature.name
                                );
                                Ok(zed::SlashCommandOutput { text, sections: vec![] })
                            }
                            Err(e) => Err(format!("Failed to approve plan: {}", e).into()),
                        }
                    }
                    None => Err("No active feature found. Use /hive-feature <name> to create one first.".into()),
                }
            }
            _ => Err(format!("Unknown action: {}. Use 'read' or 'approve'.", action).into()),
        }
    }

    fn handle_hive_task(&self, workspace_root: &PathBuf, args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        if args.is_empty() {
            return Err("Usage: /hive-task <list|sync|start|complete> [task]".into());
        }
        
        let action = &args[0];
        let status_service = StatusService::new(workspace_root);
        let task_service = TaskService::new(workspace_root);
        
        // Get active feature
        let feature = status_service.get(None)
            .map_err(|e| format!("Failed to get active feature: {}", e))?;
        
        let feature_name = feature.as_ref().map(|f| f.feature.name.as_str());
        
        match action.as_str() {
            "list" => {
                match feature_name {
                    Some(name) => {
                        match task_service.list(name) {
                            Ok(tasks) if tasks.is_empty() => {
                                let text = format!("No tasks found for feature '{}'.\n\nUse hive_tasks_sync to generate tasks from the plan.", name);
                                Ok(zed::SlashCommandOutput { text, sections: vec![] })
                            }
                            Ok(tasks) => {
                                let mut text = format!("## Tasks for '{}'\n\n", name);
                                for task in tasks {
                                    let status_icon = match task.status.to_string().as_str() {
                                        "pending" => "⏳",
                                        "in_progress" => "🔄",
                                        "done" => "✅",
                                        "blocked" => "🚫",
                                        "failed" => "❌",
                                        _ => "❓",
                                    };
                                    text.push_str(&format!("{} **{}** - {}\n", status_icon, task.folder, task.status));
                                    if let Some(summary) = task.summary {
                                        text.push_str(&format!("  > {}\n", summary));
                                    }
                                }
                                Ok(zed::SlashCommandOutput { text, sections: vec![] })
                            }
                            Err(e) => Err(format!("Failed to list tasks: {}", e).into()),
                        }
                    }
                    None => {
                        let text = "No active feature found.\n\nUse /hive-feature <name> to create one first.".to_string();
                        Ok(zed::SlashCommandOutput { text, sections: vec![] })
                    }
                }
            }
            "sync" => {
                match feature_name {
                    Some(name) => {
                        match task_service.sync(name) {
                            Ok(result) => {
                                let text = format!(
                                    "Tasks synced for '{}'.\n\n\
                                     - {} tasks created\n\
                                     - {} tasks already existed\n\n\
                                     Use /hive-task list to see all tasks.",
                                    name, result.created.len(), result.existing.len()
                                );
                                Ok(zed::SlashCommandOutput { text, sections: vec![] })
                            }
                            Err(e) => Err(format!("Failed to sync tasks: {}", e).into()),
                        }
                    }
                    None => Err("No active feature found.".into()),
                }
            }
            "start" | "complete" => {
                if args.len() < 2 {
                    return Err(format!("Usage: /hive-task {} <task-folder>", action).into());
                }
                // For start/complete, we just update status - actual worktree operations
                // should use the MCP tools for full functionality
                let text = format!(
                    "Use the Hive MCP tools for worktree operations:\n\
                     - hive_worktree_start to create a worktree\n\
                     - hive_worktree_commit to commit changes\n\
                     - hive_merge to integrate into main branch\n\n\
                     Slash command {} is a placeholder for quick status updates.",
                    action
                );
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            _ => Err(format!("Unknown action: {}. Use 'list', 'sync', 'start', or 'complete'.", action).into()),
        }
    }
}

zed::register_extension!(AgentHiveExtension);
