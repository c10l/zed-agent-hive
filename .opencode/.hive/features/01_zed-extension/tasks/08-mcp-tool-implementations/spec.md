# Task: 08-mcp-tool-implementations

## Feature: zed-extension

## Dependencies

- **4. Core Hive Operations - Task & Status** (04-core-hive-operations---task--status)
- **5. Core Hive Operations - Context & Skills** (05-core-hive-operations---context--skills)
- **6. Git Worktree Operations** (06-git-worktree-operations)
- **7. Merge Operations** (07-merge-operations)

## Plan Section

### 8. MCP Tool Implementations
**Depends on:** 4, 5, 6, 7

Wire up all Hive operations to MCP tool handlers.

**Files:**
- Modify: `src/mcp_server.rs` - Add tool call handlers
- Create: `src/tools/` - Tool handler modules organized by domain

**What:**
- Implement handlers for all 18 tools
- Map tool names to service methods
- Return proper JSON-RPC responses
- Handle errors gracefully with descriptive messages

**Tools to implement:**
- Feature: hive_feature_create, hive_feature_complete
- Plan: hive_plan_write, hive_plan_read, hive_plan_approve
- Task: hive_tasks_sync, hive_task_create, hive_task_update
- Worktree: hive_worktree_start, hive_worktree_create, hive_worktree_commit, hive_worktree_discard
- Merge: hive_merge
- Context: hive_context_write
- Status: hive_status
- AGENTS.md: hive_agents_md
- Skills: hive_skill

**Verify:** Each tool responds correctly to MCP calls in Zed

## Task Type

modification
