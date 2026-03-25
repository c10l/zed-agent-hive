//! Agent Hive Zed Extension
//!
//! Plan-first AI development workflow for Zed.
//! This extension provides the Hive MCP server as a context server
//! and convenience slash commands.

use zed_extension_api::{self as zed, ContextServerId, SlashCommand, SlashCommandArgumentCompletion, SlashCommandOutput, SlashCommandOutputSection};

struct AgentHiveExtension;

impl zed::Extension for AgentHiveExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &zed::Project,
    ) -> zed::Result<zed::Command> {
        Ok(zed::Command {
            command: "hive-mcp".to_string(),
            args: vec![],
            env: Default::default(),
        })
    }

    fn run_slash_command(
        &self,
        command: SlashCommand,
        _args: Vec<String>,
        _worktree: Option<&zed::Worktree>,
    ) -> zed::Result<SlashCommandOutput> {
        let text = match command.name.as_str() {
            "hive-status" => {
                "Use the **hive_status** MCP tool to get feature and task status.\n\n\
                 The AI assistant can call this tool directly — no need to run it manually."
                    .to_string()
            }
            "hive-feature" => {
                "Use the **hive_feature_create** MCP tool to create a new feature.\n\n\
                 Example: the AI calls `hive_feature_create` with `{\"name\": \"my-feature\"}`"
                    .to_string()
            }
            "hive-plan" => {
                "Use the **hive_plan_read** or **hive_plan_approve** MCP tools.\n\n\
                 - `hive_plan_read` — read the current plan\n\
                 - `hive_plan_approve` — approve the plan for execution\n\n\
                 You can also open `.hive/features/<name>/plan.md` directly."
                    .to_string()
            }
            "hive-task" => {
                "Use the Hive MCP tools for task operations:\n\n\
                 - **hive_tasks_sync** — generate tasks from plan\n\
                 - **hive_task_create** — create a manual task\n\
                 - **hive_task_update** — update task status/summary\n\
                 - **hive_worktree_start** — create isolated worktree\n\
                 - **hive_worktree_commit** — commit changes\n\
                 - **hive_merge** — integrate completed work"
                    .to_string()
            }
            _ => format!("Unknown slash command: {}", command.name),
        };

        Ok(SlashCommandOutput {
            text,
            sections: vec![],
        })
    }

    fn complete_slash_command_argument(
        &self,
        command: SlashCommand,
        _args: Vec<String>,
    ) -> zed::Result<Vec<SlashCommandArgumentCompletion>, String> {
        match command.name.as_str() {
            "hive-plan" => Ok(vec![
                SlashCommandArgumentCompletion {
                    label: "read".to_string(),
                    new_text: "read".to_string(),
                    run_command: true,
                },
                SlashCommandArgumentCompletion {
                    label: "approve".to_string(),
                    new_text: "approve".to_string(),
                    run_command: true,
                },
            ]),
            "hive-task" => Ok(vec![
                SlashCommandArgumentCompletion {
                    label: "list".to_string(),
                    new_text: "list".to_string(),
                    run_command: true,
                },
                SlashCommandArgumentCompletion {
                    label: "sync".to_string(),
                    new_text: "sync".to_string(),
                    run_command: true,
                },
            ]),
            _ => Ok(vec![]),
        }
    }
}

zed::register_extension!(AgentHiveExtension);
