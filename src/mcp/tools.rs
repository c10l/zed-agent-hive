//! Hive MCP Tool Definitions
//! 
//! All 18 tools for Hive operations exposed via MCP

use super::types::{Tool, ToolInputSchema};
use serde_json::json;

/// Get all Hive MCP tools
pub fn get_all_tools() -> Vec<Tool> {
    vec![
        // Feature tools
        tool_feature_create(),
        tool_feature_complete(),
        
        // Plan tools
        tool_plan_write(),
        tool_plan_read(),
        tool_plan_approve(),
        
        // Task tools
        tool_tasks_sync(),
        tool_task_create(),
        tool_task_update(),
        
        // Worktree tools
        tool_worktree_start(),
        tool_worktree_create(),
        tool_worktree_commit(),
        tool_worktree_discard(),
        
        // Merge tool
        tool_merge(),
        
        // Context tool
        tool_context_write(),
        
        // Status tool
        tool_status(),
        
        // AGENTS.md tool
        tool_agents_md(),
        
        // Skills tool
        tool_skill(),
    ]
}

// ============================================================================
// Feature Tools
// ============================================================================

fn tool_feature_create() -> Tool {
    Tool {
        name: "hive_feature_create".to_string(),
        description: Some("Create a new Hive feature for plan-first development. Use at the start of any new work to establish a planning workspace with context, plan, and task tracking.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("name", json!({
                        "type": "string",
                        "description": "Feature name (kebab-case recommended)"
                    })),
                    ("ticket", json!({
                        "type": "string",
                        "description": "Optional ticket/issue reference"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["name".to_string()]),
    }
}

fn tool_feature_complete() -> Tool {
    Tool {
        name: "hive_feature_complete".to_string(),
        description: Some("Mark a feature as completed. Use when all tasks are done and the feature is ready for final integration. This is irreversible.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![("name", json!({
                    "type": "string",
                    "description": "Feature name to mark as completed"
                }))]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["name".to_string()]),
    }
}

// ============================================================================
// Plan Tools
// ============================================================================

fn tool_plan_write() -> Tool {
    Tool {
        name: "hive_plan_write".to_string(),
        description: Some("Write or update the plan.md for a feature. plan.md is the human-facing review surface and execution truth. Include a concise summary before ## Tasks, and optionally include a Mermaid dependency or sequence overview in that pre-task summary only. Use markdown with ### numbered headers for tasks. Clears existing plan review comments when plan is rewritten.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("content", json!({
                        "type": "string",
                        "description": "Plan content in markdown. Use ### 1. Task Name format for tasks."
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "content".to_string()]),
    }
}

fn tool_plan_read() -> Tool {
    Tool {
        name: "hive_plan_read".to_string(),
        description: Some("Read the plan.md and related review comments for a feature. Use to check the in-plan human-facing summary, task structure, status, and user feedback before making changes.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![("feature", json!({
                    "type": "string",
                    "description": "Feature name"
                }))]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string()]),
    }
}

fn tool_plan_approve() -> Tool {
    Tool {
        name: "hive_plan_approve".to_string(),
        description: Some("Approve a plan for execution. Use after the user has reviewed plan.md, including the human-facing summary before ## Tasks, and resolved any comments. Changes feature status to approved.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![("feature", json!({
                    "type": "string",
                    "description": "Feature name"
                }))]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string()]),
    }
}

// ============================================================================
// Task Tools
// ============================================================================

fn tool_tasks_sync() -> Tool {
    Tool {
        name: "hive_tasks_sync".to_string(),
        description: Some("Generate tasks from an approved plan. Parses ### numbered headers and creates task folders. Use after hive_plan_approve to create executable tasks.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![("feature", json!({
                    "type": "string",
                    "description": "Feature name"
                }))]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string()]),
    }
}

fn tool_task_create() -> Tool {
    Tool {
        name: "hive_task_create".to_string(),
        description: Some("Create a task manually, not from the plan. Use for ad-hoc work or tasks discovered during execution.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("name", json!({
                        "type": "string",
                        "description": "Task name"
                    })),
                    ("order", json!({
                        "type": "number",
                        "description": "Optional order number for the task"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "name".to_string()]),
    }
}

fn tool_task_update() -> Tool {
    Tool {
        name: "hive_task_update".to_string(),
        description: Some("Update a task status or summary. Use to track progress or add notes about completed work.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("task", json!({
                        "type": "string",
                        "description": "Task folder name"
                    })),
                    ("status", json!({
                        "type": "string",
                        "enum": ["pending", "in_progress", "done", "cancelled"],
                        "description": "New status"
                    })),
                    ("summary", json!({
                        "type": "string",
                        "description": "Summary of what was done"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "task".to_string()]),
    }
}

// ============================================================================
// Worktree Tools
// ============================================================================

fn tool_worktree_start() -> Tool {
    Tool {
        name: "hive_worktree_start".to_string(),
        description: Some("Create a git worktree for a pending/in-progress task. Use for normal task starts.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("task", json!({
                        "type": "string",
                        "description": "Task folder name"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "task".to_string()]),
    }
}

fn tool_worktree_create() -> Tool {
    Tool {
        name: "hive_worktree_create".to_string(),
        description: Some("Resume a blocked task in its existing worktree. Requires continueFrom: \"blocked\" and a decision.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("task", json!({
                        "type": "string",
                        "description": "Task folder name"
                    })),
                    ("continueFrom", json!({
                        "type": "string",
                        "enum": ["blocked"],
                        "description": "Resume a blocked task"
                    })),
                    ("decision", json!({
                        "type": "string",
                        "description": "Answer to blocker question when continuing"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "task".to_string(), "continueFrom".to_string()]),
    }
}

fn tool_worktree_commit() -> Tool {
    Tool {
        name: "hive_worktree_commit".to_string(),
        description: Some("Commit changes in worktree and mark task done. Does NOT merge - use hive_merge for that. Use when task implementation is finished.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("task", json!({
                        "type": "string",
                        "description": "Task folder name"
                    })),
                    ("summary", json!({
                        "type": "string",
                        "description": "Summary of what was done"
                    })),
                    ("message", json!({
                        "type": "string",
                        "description": "Optional git commit message; subject/body allowed. Empty uses default."
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "task".to_string(), "summary".to_string()]),
    }
}

fn tool_worktree_discard() -> Tool {
    Tool {
        name: "hive_worktree_discard".to_string(),
        description: Some("Discard all changes and remove worktree. Use when task approach is wrong and needs restart. This is destructive and irreversible.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("task", json!({
                        "type": "string",
                        "description": "Task folder name"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "task".to_string()]),
    }
}

// ============================================================================
// Merge Tool
// ============================================================================

fn tool_merge() -> Tool {
    Tool {
        name: "hive_merge".to_string(),
        description: Some("Merge a completed task branch into current branch. Supports merge, squash, or rebase strategies. Use after hive_worktree_commit to integrate changes.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("task", json!({
                        "type": "string",
                        "description": "Task folder name"
                    })),
                    ("strategy", json!({
                        "type": "string",
                        "enum": ["merge", "squash", "rebase"],
                        "description": "Merge strategy (default: merge)"
                    })),
                    ("message", json!({
                        "type": "string",
                        "description": "Optional merge commit message for merge/squash only. Empty uses default."
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "task".to_string()]),
    }
}

// ============================================================================
// Context Tool
// ============================================================================

fn tool_context_write() -> Tool {
    Tool {
        name: "hive_context_write".to_string(),
        description: Some("Write a context file to store research findings, decisions, or reference material. Context persists across sessions.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name"
                    })),
                    ("name", json!({
                        "type": "string",
                        "description": "Context file name (without .md)"
                    })),
                    ("content", json!({
                        "type": "string",
                        "description": "Context content in markdown"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["feature".to_string(), "name".to_string(), "content".to_string()]),
    }
}

// ============================================================================
// Status Tool
// ============================================================================

fn tool_status() -> Tool {
    Tool {
        name: "hive_status".to_string(),
        description: Some("Get comprehensive status of a feature including plan, tasks, and context. Returns JSON with all relevant state for resuming work.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![("feature", json!({
                    "type": "string",
                    "description": "Feature name (optional, uses active feature if omitted)"
                }))]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec![]),
    }
}

// ============================================================================
// AGENTS.md Tool
// ============================================================================

fn tool_agents_md() -> Tool {
    Tool {
        name: "hive_agents_md".to_string(),
        description: Some("Initialize, sync, or apply changes to AGENTS.md. Actions: init (scan and generate), sync (update from context), apply (write to disk).".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![
                    ("action", json!({
                        "type": "string",
                        "enum": ["init", "sync", "apply"],
                        "description": "Action to perform"
                    })),
                    ("feature", json!({
                        "type": "string",
                        "description": "Feature name (required for sync)"
                    })),
                    ("content", json!({
                        "type": "string",
                        "description": "Content to apply (required for apply)"
                    })),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["action".to_string()]),
    }
}

// ============================================================================
// Skills Tool
// ============================================================================

fn tool_skill() -> Tool {
    Tool {
        name: "hive_skill".to_string(),
        description: Some("Load a skill by name from .github/skills/, .claude/skills/, or .opencode/skill/. Returns the SKILL.md content with workflow instructions.".to_string()),
        input_schema: ToolInputSchema::object()
            .with_properties(
                vec![("name", json!({
                    "type": "string",
                    "description": "Skill name (e.g. writing-plans, brainstorming, test-driven-development)"
                }))]
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
            )
            .with_required(vec!["name".to_string()]),
    }
}
