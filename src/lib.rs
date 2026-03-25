//! Agent Hive Zed Extension
//! 
//! Plan-first AI development workflow for Zed.

pub mod hive;
pub mod mcp;
pub mod mcp_server;
pub mod tools;
pub mod utils;

use zed_extension_api::{self as zed, Result};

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
        // For now, return a placeholder command
        // The actual MCP server will be implemented in a separate binary
        Ok(zed::Command {
            command: "echo".to_string(),
            args: vec!["Hive MCP server placeholder".to_string()],
            env: Default::default(),
        })
    }

    fn run_slash_command(
        &self,
        command: zed::SlashCommand,
        args: Vec<String>,
        _worktree: Option<&zed::Worktree>,
    ) -> Result<zed::SlashCommandOutput> {
        match command.name.as_str() {
            "hive-status" => self.handle_hive_status(args),
            "hive-feature" => self.handle_hive_feature(args),
            "hive-plan" => self.handle_hive_plan(args),
            "hive-task" => self.handle_hive_task(args),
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
            ]),
            _ => Ok(vec![]),
        }
    }
}

impl AgentHiveExtension {
    fn handle_hive_status(&self, _args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        // TODO: Implement actual status check using hive module
        let text = "Hive Status: No active feature.\n\nUse /hive-feature <name> to create a new feature.".to_string();
        Ok(zed::SlashCommandOutput {
            text,
            sections: vec![],
        })
    }

    fn handle_hive_feature(&self, args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        if args.is_empty() {
            return Err("Usage: /hive-feature <name>".into());
        }
        let name = &args[0];
        // TODO: Implement actual feature creation using hive::FeatureService
        let text = format!("Feature '{}' created.\n\nUse the Hive MCP tools to write a plan.", name);
        Ok(zed::SlashCommandOutput {
            text,
            sections: vec![zed::SlashCommandOutputSection {
                range: (0..text.len()).into(),
                label: format!("Feature: {}", name),
            }],
        })
    }

    fn handle_hive_plan(&self, args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        if args.is_empty() {
            return Err("Usage: /hive-plan <read|approve>".into());
        }
        let action = &args[0];
        match action.as_str() {
            "read" => {
                // TODO: Implement actual plan reading using hive::PlanService
                let text = "Plan: No plan found.\n\nUse the Hive MCP tools to write a plan.".to_string();
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            "approve" => {
                // TODO: Implement actual plan approval using hive::PlanService
                let text = "Plan approved.\n\nUse /hive-task sync to generate tasks.".to_string();
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            _ => Err(format!("Unknown action: {}. Use 'read' or 'approve'.", action).into()),
        }
    }

    fn handle_hive_task(&self, args: Vec<String>) -> Result<zed::SlashCommandOutput> {
        if args.is_empty() {
            return Err("Usage: /hive-task <list|start|complete> [task]".into());
        }
        let action = &args[0];
        match action.as_str() {
            "list" => {
                // TODO: Implement actual task listing using hive::TaskService
                let text = "Tasks: No tasks found.\n\nUse /hive-plan approve first, then sync tasks.".to_string();
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            "start" => {
                if args.len() < 2 {
                    return Err("Usage: /hive-task start <task-name>".into());
                }
                let task = &args[1];
                // TODO: Implement actual task start using hive::WorktreeService
                let text = format!("Task '{}' started in isolated worktree.", task);
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            "complete" => {
                if args.len() < 2 {
                    return Err("Usage: /hive-task complete <task-name>".into());
                }
                let task = &args[1];
                // TODO: Implement actual task completion using hive::WorktreeService
                let text = format!("Task '{}' completed. Use hive_merge to integrate changes.", task);
                Ok(zed::SlashCommandOutput { text, sections: vec![] })
            }
            _ => Err(format!("Unknown action: {}. Use 'list', 'start', or 'complete'.", action).into()),
        }
    }
}

zed::register_extension!(AgentHiveExtension);
