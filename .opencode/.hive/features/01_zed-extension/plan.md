# Zed Extension for Agent Hive - Implementation Plan

## Discovery

### Original Request
Create a Zed extension for the opencode agent-hive plugin, similar to the existing VS Code extension.

### Research Conducted

**Q: What extension capabilities does Zed provide?**
A: Zed extensions support:
- MCP Server Extensions (context servers for AI tools)
- Slash Command Extensions (quick actions in assistant panel)
- Agent Server Extensions (external AI agents via ACP - deprecated in favor of ACP Registry)
- No sidebar/tree-view API like VS Code

**Q: What is the VS Code extension structure?**
A: The vscode-hive package provides:
- 18 LanguageModelTools for Copilot integration
- Sidebar tree view for features/tasks
- Plan review with inline comments
- Commands for feature creation, approval, task management
- Depends on hive-core npm package for operations

**Q: How should we implement core logic?**
A: Decision: Reimplement in Rust (not shell out to Node.js)
- Better performance
- Simpler deployment (single binary)
- No external dependencies
- Matches Zed's architecture

**Q: How to handle plan review without sidebar?**
A: Decision: File-based workflow
- User opens plan.md in editor
- Uses native Zed comments or edits directly  
- AI reads file + comments via MCP tools
- User approves via slash command or tool call

**Q: What license to use?**
A: AGPLv3 (per user requirement)

### External References
- Zed Extension Docs: https://zed.dev/docs/extensions/developing-extensions
- MCP Protocol: https://modelcontextprotocol.io/specification
- VS Code Extension: https://github.com/tctinh/agent-hive/tree/main/packages/vscode-hive
- hive-core: https://github.com/tctinh/agent-hive/tree/main/packages/hive-core

## Non-Goals

- Multi-workspace support (multiple `.hive/` roots)
- Conflict resolution for concurrent plan edits
- OpenCode CLI integration (future iteration)
- Visual sidebar/tree-view (Zed doesn't support this)

## Overview

Create a Zed extension that provides Agent Hive integration for Zed's AI Assistant Panel, enabling plan-first development workflows similar to the existing VS Code extension.

## Architecture Comparison

| Aspect | VS Code Extension | Zed Extension |
|--------|------------------|---------------|
| **Language** | TypeScript | Rust (compiled to WASM) |
| **UI** | Sidebar tree view | No sidebar API - uses Assistant Panel |
| **Tools** | LanguageModelTools API | MCP Server |
| **Commands** | VS Code commands | Slash commands |
| **Core Logic** | `hive-core` npm package | Reimplemented in Rust |

## Project Structure

```
zed-agent-hive/
├── extension.toml          # Extension manifest
├── Cargo.toml              # Rust dependencies
├── src/
│   ├── lib.rs              # Extension entry point
│   ├── mcp_server.rs       # MCP server implementation
│   ├── slash_commands.rs   # Slash command handlers
│   ├── hive/
│   │   ├── mod.rs          # Hive operations module
│   │   ├── feature.rs      # Feature management
│   │   ├── plan.rs         # Plan management
│   │   ├── task.rs         # Task management
│   │   ├── worktree.rs     # Git worktree operations
│   │   └── context.rs      # Context file management
│   └── utils/
│       ├── paths.rs        # Path utilities
│       └── json.rs         # JSON helpers
├── LICENSE                 # AGPLv3
└── README.md
```

## Tasks

### 1. Extension Scaffold
**Depends on:** none

Create the basic Zed extension structure with manifest and Rust project setup.

**Files:**
- Create: `extension.toml` - Extension manifest with MCP server registration
- Create: `Cargo.toml` - Rust project with zed_extension_api, serde, tokio, git2 dependencies
- Create: `src/lib.rs` - Extension entry point with registration macro
- Create: `LICENSE` - AGPLv3 license text
- Create: `README.md` - Basic documentation

**What:**
- Define extension ID, name, version in extension.toml
- Register MCP context server in manifest
- Set up Cargo.toml with required dependencies
- Implement empty Extension trait to verify compilation

**Verify:** `cargo build --release` compiles without errors

### 2. MCP Server Foundation
**Depends on:** 1

Implement the MCP server binary that Zed spawns to communicate with the extension.

**Files:**
- Create: `src/mcp_server.rs` - MCP protocol implementation
- Create: `src/mcp/` - MCP protocol types (request, response, tool definitions)

**What:**
- Implement MCP protocol handshake (initialize, initialized)
- Define tool list response with all 18 Hive tool schemas
- Implement tool call dispatch mechanism
- Handle JSON-RPC message framing (content-length headers)

**References:**
- MCP spec: https://modelcontextprotocol.io/specification
- Zed MCP docs: https://zed.dev/docs/extensions/mcp-extensions

**Verify:** Extension loads in Zed and appears in context servers list

### 3. Core Hive Operations - Feature & Plan
**Depends on:** 1

Port feature and plan management operations from hive-core to Rust.

**Files:**
- Create: `src/hive/mod.rs` - Module exports
- Create: `src/hive/feature.rs` - Feature CRUD operations
- Create: `src/hive/plan.rs` - Plan read/write/approve
- Create: `src/hive/types.rs` - Shared data structures (Feature, Plan, Status enums)
- Create: `src/utils/paths.rs` - Hive path utilities

**What:**
- `FeatureService::create(name, ticket?)` - Creates `.hive/features/{name}/feature.json`
- `FeatureService::get(name)` - Reads feature.json
- `FeatureService::list()` - Lists all features
- `FeatureService::update_status(name, status)` - Updates feature status
- `PlanService::read(feature)` - Reads plan.md
- `PlanService::write(feature, content)` - Writes plan.md, clears comments
- `PlanService::approve(feature)` - Updates status to approved

**Verify:** Unit tests pass for feature and plan operations

### 4. Core Hive Operations - Task & Status
**Depends on:** 3

Port task management and status operations.

**Files:**
- Create: `src/hive/task.rs` - Task synchronization and updates
- Create: `src/hive/status.rs` - hive_status tool implementation

**What:**
- `TaskService::sync(feature)` - Parses plan.md ### headers, creates task folders
- `TaskService::update(feature, task, status, summary?)` - Updates task status
- `TaskService::list(feature)` - Lists all tasks with status
- `StatusService::get(feature?)` - Returns comprehensive feature state

**Verify:** Unit tests pass for task sync and status operations

### 5. Core Hive Operations - Context & Skills
**Depends on:** 3

Port context file and skill management operations.

**Files:**
- Create: `src/hive/context.rs` - Context file management
- Create: `src/hive/skill.rs` - Skill loading from various paths

**What:**
- `ContextService::write(feature, name, content)` - Writes context files
- `ContextService::list(feature)` - Lists context files
- `SkillService::load(name)` - Loads skill from .opencode/skill/, .claude/skills/, .github/skills/

**Verify:** Unit tests pass for context and skill operations

### 6. Git Worktree Operations
**Depends on:** 4

Implement git worktree management for task isolation.

**Files:**
- Create: `src/hive/worktree.rs` - Worktree operations using git2 crate

**What:**
- `WorktreeService::create(feature, task)` - Creates worktree at `.hive/worktrees/{feature}/{task}`
- `WorktreeService::commit(feature, task, message)` - Commits changes in worktree
- `WorktreeService::discard(feature, task)` - Removes worktree and branch
- `WorktreeService::list(feature?)` - Lists active worktrees
- Branch naming convention: `hive/{feature}/{task}`

**Must NOT:**
- Modify the main branch directly
- Leave orphaned worktrees on failure

**Verify:** Unit tests with temporary git repositories

### 7. Merge Operations
**Depends on:** 6

Implement branch merging for completed tasks.

**Files:**
- Modify: `src/hive/worktree.rs` - Add merge functionality

**What:**
- `MergeService::merge(feature, task, strategy?, message?)` - Merges task branch
- Support strategies: merge, squash, rebase
- Cleanup worktree after successful merge

**Verify:** Unit tests for each merge strategy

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

### 9. Slash Commands
**Depends on:** 4

Implement slash commands for quick actions.

**Files:**
- Modify: `extension.toml` - Add slash_commands definitions
- Create: `src/slash_commands.rs` - Command implementations

**What:**
- `/hive-status` - Show current feature and task status
- `/hive-feature <name>` - Create a new feature
- `/hive-plan <action>` - Read/approve current plan (actions: read, approve)
- `/hive-task <action> <task>` - Manage tasks (actions: start, complete, list)

**Verify:** Commands appear in Zed's assistant panel autocomplete

### 10. Slash Command Completions
**Depends on:** 9

Implement tab completion for slash command arguments.

**Files:**
- Modify: `src/slash_commands.rs` - Add `complete_slash_command_argument`

**What:**
- Feature names from `.hive/features/` directory
- Task names from current active feature
- Status values (pending, in_progress, done, cancelled)
- Plan actions (read, approve)
- Task actions (start, complete, list)

**Verify:** Tab completion shows relevant options in Zed

### 11. Extension Icon
**Depends on:** none

Create and integrate the extension icon.

**Files:**
- Create: `icon.svg` - 16x16 honeycomb icon

**What:**
- Create minimalist hexagonal honeycomb SVG
- Ensure works in monochrome (Zed auto-converts)
- Add to extension.toml

**Prompt for icon generation:**
```
Create a minimalist, monochrome SVG icon for a "Hive" developer tools extension.
Design requirements:
- Size: 16x16 pixels with 1-2px padding
- Style: Flat, geometric, suitable for conversion to monochrome
- Subject: A stylized hexagonal honeycomb pattern representing a "hive"
- The hexagon should be recognizable even at small sizes
- Use simple shapes (no gradients, complex shadows)
- Consider incorporating a small geometric dot element inside one hexagon
```

**Verify:** Icon displays correctly in Zed extension list

### 12. Documentation & Publishing
**Depends on:** 8, 10

Complete documentation and prepare for publishing.

**Files:**
- Modify: `README.md` - Full usage documentation
- Create: `CHANGELOG.md` - Version history

**What:**
- Document all MCP tools with examples
- Document slash commands
- Add installation instructions
- Add configuration options
- Test on macOS, Linux
- Prepare PR for zed-industries/extensions

**Verify:** README renders correctly, all links work