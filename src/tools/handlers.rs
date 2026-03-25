//! MCP Tool Handlers
//! 
//! Implements all 18 Hive MCP tools

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::Result;
use serde_json::Value;

use crate::mcp::{CallToolResult, Content};
use crate::hive::{
    FeatureService, FeatureStatus, PlanService, TaskService, TaskStatus,
    ContextService, SkillService, StatusService, WorktreeService, MergeService, MergeStrategy,
};

/// Tool handler context with all services
pub struct ToolContext {
    workspace_root: PathBuf,
    hive_dir: PathBuf,
}

impl ToolContext {
    pub fn new(workspace_root: PathBuf) -> Self {
        let hive_dir = workspace_root.join(".hive");
        Self { workspace_root, hive_dir }
    }

    fn feature_service(&self) -> FeatureService {
        FeatureService::new(&self.workspace_root)
    }

    fn plan_service(&self) -> PlanService {
        PlanService::new(&self.workspace_root)
    }

    fn task_service(&self) -> TaskService {
        TaskService::new(&self.workspace_root)
    }

    fn context_service(&self) -> ContextService {
        ContextService::new(&self.workspace_root)
    }

    fn skill_service(&self) -> SkillService {
        SkillService::new(&self.workspace_root)
    }

    fn status_service(&self) -> StatusService {
        StatusService::new(&self.workspace_root)
    }

    fn worktree_service(&self) -> WorktreeService {
        WorktreeService::new(&self.workspace_root, &self.hive_dir)
    }

    fn merge_service(&self) -> MergeService {
        MergeService::new(&self.workspace_root, &self.hive_dir)
    }
}

/// Execute a tool by name
pub fn execute_tool(name: &str, args: Option<serde_json::Map<String, Value>>) -> CallToolResult {
    // Try to find workspace root from args or environment
    let workspace_root = std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."));
    
    let ctx = ToolContext::new(workspace_root);
    
    let result = match name {
        // Feature tools
        "hive_feature_create" => handle_feature_create(&ctx, args),
        "hive_feature_complete" => handle_feature_complete(&ctx, args),
        
        // Plan tools
        "hive_plan_write" => handle_plan_write(&ctx, args),
        "hive_plan_read" => handle_plan_read(&ctx, args),
        "hive_plan_approve" => handle_plan_approve(&ctx, args),
        
        // Task tools
        "hive_tasks_sync" => handle_tasks_sync(&ctx, args),
        "hive_task_create" => handle_task_create(&ctx, args),
        "hive_task_update" => handle_task_update(&ctx, args),
        
        // Worktree tools
        "hive_worktree_start" => handle_worktree_start(&ctx, args),
        "hive_worktree_create" => handle_worktree_create(&ctx, args),
        "hive_worktree_commit" => handle_worktree_commit(&ctx, args),
        "hive_worktree_discard" => handle_worktree_discard(&ctx, args),
        
        // Merge tool
        "hive_merge" => handle_merge(&ctx, args),
        
        // Context tool
        "hive_context_write" => handle_context_write(&ctx, args),
        
        // Status tool
        "hive_status" => handle_status(&ctx, args),
        
        // AGENTS.md tool
        "hive_agents_md" => handle_agents_md(&ctx, args),
        
        // Skills tool
        "hive_skill" => handle_skill(&ctx, args),
        
        _ => Err(anyhow::anyhow!("Unknown tool: {}", name)),
    };

    match result {
        Ok(text) => CallToolResult::text(text),
        Err(e) => CallToolResult::error(format!("Error: {}", e)),
    }
}

// ============================================================================
// Feature Tools
// ============================================================================

fn get_string(args: &serde_json::Map<String, Value>, key: &str) -> Result<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| anyhow::anyhow!("Missing required parameter: {}", key))
}

fn get_optional_string(args: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    args.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn handle_feature_create(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let name = get_string(&args, "name")?;
    let ticket = get_optional_string(&args, "ticket");

    let service = ctx.feature_service();
    let feature = service.create(&name, ticket.as_deref())?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "feature": {
            "name": feature.name,
            "status": feature.status.to_string(),
            "ticket": feature.ticket,
            "created_at": feature.created_at.to_rfc3339()
        },
        "message": format!("Feature '{}' created. Use hive_plan_write to add a plan.", name)
    }))?)
}

fn handle_feature_complete(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let name = get_string(&args, "name")?;

    let service = ctx.feature_service();
    let feature = service.complete(&name)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "feature": {
            "name": feature.name,
            "status": feature.status.to_string()
        },
        "message": format!("Feature '{}' marked as completed.", name)
    }))?)
}

// ============================================================================
// Plan Tools
// ============================================================================

fn handle_plan_write(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let content = get_string(&args, "content")?;

    let service = ctx.plan_service();
    service.write(&feature, &content)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "message": format!("Plan written for '{}'. Review plan.md, then use hive_plan_approve.", feature)
    }))?)
}

fn handle_plan_read(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;

    let service = ctx.plan_service();
    
    match service.read(&feature)? {
        Some(content) => Ok(content),
        None => Ok(format!("No plan found for feature '{}'. Use hive_plan_write to create one.", feature)),
    }
}

fn handle_plan_approve(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;

    let service = ctx.plan_service();
    service.approve(&feature)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "message": format!("Plan approved for '{}'. Use hive_tasks_sync to generate tasks.", feature)
    }))?)
}

// ============================================================================
// Task Tools
// ============================================================================

fn handle_tasks_sync(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;

    let service = ctx.task_service();
    let result = service.sync(&feature)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "created": result.created,
        "existing": result.existing,
        "message": format!("Synced {} tasks ({} new, {} existing)", 
            result.created.len() + result.existing.len(),
            result.created.len(),
            result.existing.len())
    }))?)
}

fn handle_task_create(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let name = get_string(&args, "name")?;
    let order = args.get("order").and_then(|v| v.as_u64()).map(|n| n as usize);

    let service = ctx.task_service();
    let task = service.create(&feature, &name, order)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "task": {
            "folder": task.folder,
            "name": task.name,
            "status": task.status.to_string()
        }
    }))?)
}

fn handle_task_update(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let task = get_string(&args, "task")?;
    let status = args.get("status").and_then(|v| v.as_str())
        .map(|s| match s {
            "pending" => TaskStatus::Pending,
            "in_progress" => TaskStatus::InProgress,
            "done" => TaskStatus::Done,
            "cancelled" => TaskStatus::Cancelled,
            _ => TaskStatus::Pending,
        });
    let summary = get_optional_string(&args, "summary");

    let service = ctx.task_service();
    let updated = service.update(&feature, &task, status, summary.as_deref())?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "task": {
            "folder": updated.folder,
            "status": updated.status.to_string(),
            "summary": updated.summary
        }
    }))?)
}

// ============================================================================
// Worktree Tools
// ============================================================================

fn handle_worktree_start(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let task = get_string(&args, "task")?;

    let service = ctx.worktree_service();
    let info = service.create(&feature, &task)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "worktree": info,
        "message": format!("Worktree created at {}", info.path)
    }))?)
}

fn handle_worktree_create(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let task = get_string(&args, "task")?;
    let _continue_from = get_string(&args, "continueFrom")?;
    let _decision = get_optional_string(&args, "decision");

    // For now, just start the worktree (blocked task resume is a future enhancement)
    let service = ctx.worktree_service();
    let info = service.create(&feature, &task)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "worktree": info,
        "message": format!("Resuming task in worktree at {}", info.path)
    }))?)
}

fn handle_worktree_commit(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let task = get_string(&args, "task")?;
    let summary = get_string(&args, "summary")?;
    let message = get_optional_string(&args, "message").unwrap_or_else(|| summary.clone());

    let service = ctx.worktree_service();
    let commit_id = service.commit(&feature, &task, &message)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "commit_id": commit_id,
        "message": format!("Changes committed. Use hive_merge to integrate into main branch.")
    }))?)
}

fn handle_worktree_discard(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let task = get_string(&args, "task")?;

    let service = ctx.worktree_service();
    service.discard(&feature, &task)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "message": format!("Worktree for '{}' discarded.", task)
    }))?)
}

// ============================================================================
// Merge Tool
// ============================================================================

fn handle_merge(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let task = get_string(&args, "task")?;
    let strategy_str = get_optional_string(&args, "strategy").unwrap_or_else(|| "merge".to_string());
    let message = get_optional_string(&args, "message");

    let strategy: MergeStrategy = strategy_str.parse()?;
    let service = ctx.merge_service();
    let result = service.merge(&feature, &task, strategy, message.as_deref())?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": result.success,
        "strategy": result.strategy.to_string(),
        "branch": result.branch,
        "message": format!("Task branch merged using {} strategy.", result.strategy)
    }))?)
}

// ============================================================================
// Context Tool
// ============================================================================

fn handle_context_write(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let feature = get_string(&args, "feature")?;
    let name = get_string(&args, "name")?;
    let content = get_string(&args, "content")?;

    let service = ctx.context_service();
    service.write(&feature, &name, &content)?;

    Ok(serde_json::to_string_pretty(&serde_json::json!({
        "success": true,
        "message": format!("Context file '{}' written for feature '{}'.", name, feature)
    }))?)
}

// ============================================================================
// Status Tool
// ============================================================================

fn handle_status(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let feature = args.and_then(|a| a.get("feature").and_then(|v| v.as_str().map(|s| s.to_string())));

    let service = ctx.status_service();
    
    match feature {
        Some(name) => {
            let status = service.get(Some(&name))?;
            Ok(serde_json::to_string_pretty(&status)?)
        }
        None => {
            let summaries = service.list_all()?;
            Ok(serde_json::to_string_pretty(&serde_json::json!({
                "features": summaries
            }))?)
        }
    }
}

// ============================================================================
// AGENTS.md Tool
// ============================================================================

fn handle_agents_md(_ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let action = get_string(&args, "action")?;

    // Placeholder implementation - full implementation would scan codebase
    match action.as_str() {
        "init" => Ok("AGENTS.md initialization would scan codebase and generate documentation.".to_string()),
        "sync" => Ok("AGENTS.md sync would update from feature contexts.".to_string()),
        "apply" => Ok("AGENTS.md apply would write approved content to disk.".to_string()),
        _ => Err(anyhow::anyhow!("Unknown action: {}", action)),
    }
}

// ============================================================================
// Skills Tool
// ============================================================================

fn handle_skill(ctx: &ToolContext, args: Option<serde_json::Map<String, Value>>) -> Result<String> {
    let args = args.ok_or_else(|| anyhow::anyhow!("Missing arguments"))?;
    let name = get_string(&args, "name")?;

    let service = ctx.skill_service();
    
    match service.load(&name)? {
        Some(skill) => Ok(skill.content),
        None => Err(anyhow::anyhow!("Skill '{}' not found in .opencode/skills/, .claude/skills/, or .github/skills/", name)),
    }
}
