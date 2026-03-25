# Changelog

All notable changes to the Agent Hive Zed Extension will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-03-25

### Added

#### Core Infrastructure
- Initial Zed extension scaffold with manifest and Cargo.toml
- MCP server foundation with JSON-RPC 2.0 protocol support
- Extension icon (honeycomb SVG design)

#### MCP Tools (18 tools)
- **Feature tools**: `hive_feature_create`, `hive_feature_complete`
- **Plan tools**: `hive_plan_write`, `hive_plan_read`, `hive_plan_approve`
- **Task tools**: `hive_tasks_sync`, `hive_task_create`, `hive_task_update`
- **Worktree tools**: `hive_worktree_start`, `hive_worktree_create`, `hive_worktree_commit`, `hive_worktree_discard`
- **Merge tool**: `hive_merge` (merge/squash/rebase strategies)
- **Context tool**: `hive_context_write`
- **Status tool**: `hive_status`
- **AGENTS.md tool**: `hive_agents_md`
- **Skills tool**: `hive_skill`

#### Slash Commands
- `/hive-status` - Show feature status with task counts
- `/hive-feature <name> [ticket]` - Create new feature
- `/hive-plan <read|approve>` - Read or approve plan
- `/hive-task <list|sync|start|complete>` - Task management

#### Core Services
- `FeatureService` - Feature CRUD operations
- `PlanService` - Plan read/write/approve, task parsing
- `TaskService` - Task sync, create, update, list
- `ContextService` - Context file management
- `SkillService` - Skill loading from multiple paths
- `StatusService` - Comprehensive status reporting
- `WorktreeService` - Git worktree management
- `MergeService` - Branch merging with strategies

#### Utilities
- Path utilities for Hive directory structure
- JSON-RPC message framing

### Technical Details
- Built with Rust and `zed_extension_api`
- Uses `git2` crate for repository operations
- JSON Schema for tool input validation
- AGPL-3.0 license

[0.1.0]: https://github.com/tctinh/agent-hive/releases/tag/v0.1.0
