# Agent Hive - Zed Extension

[![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](https://www.gnu.org/licenses/agpl-3.0)

**From Vibe Coding to Hive Coding** — Plan-first AI development workflow for Zed.

## Overview

This Zed extension brings [Agent Hive](https://github.com/tctinh/agent-hive) to Zed's AI Assistant Panel, enabling:

- **Plan-first development** — AI writes plans, you review, then it executes
- **Task isolation** — Each task runs in its own git worktree
- **Context persistence** — Research and decisions saved across sessions
- **Parallel execution** — Multiple tasks can run concurrently

## Installation

### From Zed Extensions

1. Open Zed
2. Run `zed: extensions` command
3. Search for "Agent Hive"
4. Click Install

### From Source (Development)

```bash
# Clone the repository
git clone https://github.com/tctinh/agent-hive.git
cd agent-hive

# Build the extension
cargo build --release

# Install as dev extension in Zed
# In Zed, run: zed: install dev extension
# Select the zed-agent-hive directory
```

## Features

### MCP Tools

The extension provides 18 MCP tools accessible from Zed's Assistant Panel:

#### Feature Management

| Tool | Description |
|------|-------------|
| `hive_feature_create` | Create a new feature with optional ticket reference |
| `hive_feature_complete` | Mark a feature as completed |

#### Plan Management

| Tool | Description |
|------|-------------|
| `hive_plan_write` | Write or update the plan.md for a feature |
| `hive_plan_read` | Read the plan and review comments |
| `hive_plan_approve` | Approve the plan for execution |

#### Task Management

| Tool | Description |
|------|-------------|
| `hive_tasks_sync` | Generate tasks from approved plan |
| `hive_task_create` | Create a manual task |
| `hive_task_update` | Update task status or summary |

#### Worktree Operations

| Tool | Description |
|------|-------------|
| `hive_worktree_start` | Create worktree for a task |
| `hive_worktree_create` | Resume a blocked task |
| `hive_worktree_commit` | Commit changes in worktree |
| `hive_worktree_discard` | Discard worktree and changes |

#### Branch Merging

| Tool | Description |
|------|-------------|
| `hive_merge` | Merge task branch (merge/squash/rebase) |

#### Context & Status

| Tool | Description |
|------|-------------|
| `hive_context_write` | Write context file for feature |
| `hive_status` | Get comprehensive feature status |
| `hive_agents_md` | Manage AGENTS.md |
| `hive_skill` | Load skill from project |

### Slash Commands

Quick actions in Zed's Assistant Panel:

```
/hive-status              Show all features and progress
/hive-feature <name> [ticket]  Create a new feature
/hive-plan <read|approve>      Read or approve current plan
/hive-task <list|sync|...>     Manage tasks
```

#### Tab Completions

- `/hive-plan` → `read`, `approve`
- `/hive-task` → `list`, `sync`, `start`, `complete`

## Usage

### Quick Start

1. **Create a feature**: `/hive-feature my-feature`
2. **Write a plan**: Use `hive_plan_write` MCP tool
3. **Review**: Open `.hive/features/my-feature/plan.md`
4. **Approve**: `/hive-plan approve`
5. **Sync tasks**: Use `hive_tasks_sync` to generate task folders
6. **Execute**: Start tasks in isolated worktrees

### Workflow Example

```
# In Zed Assistant Panel:

User: I want to add user authentication

AI: I'll create a feature and write a plan...
   [calls hive_feature_create(name: "user-auth")]
   [calls hive_plan_write(feature: "user-auth", content: "...")]

User: [reviews plan.md]

User: /hive-plan approve

AI: [calls hive_plan_approve(feature: "user-auth")]
   [calls hive_tasks_sync(feature: "user-auth")]
   
User: [starts tasks via worktree tools]
```

## Project Structure

```
.hive/
├── features/
│   └── 01_user-auth/
│       ├── feature.json     # Feature metadata
│       ├── plan.md          # Human-facing plan
│       ├── APPROVED         # Approval marker
│       ├── tasks/           # Task folders
│       │   ├── 01-setup-models/
│       │   │   ├── status.json
│       │   │   └── spec.md
│       │   └── 02-add-routes/
│       └── context/         # Persistent knowledge
│           └── architecture.md
└── .worktrees/              # Isolated git worktrees
```

## Configuration

The extension automatically detects the workspace root and `.hive/` directory. No additional configuration required.

## Requirements

- **Zed** v0.160.0 or later
- **Git** (for worktree operations)
- **Rust** (for building from source)

## Development

### Building

```bash
cargo build --release
```

### Testing

```bash
cargo test
```

### Project Structure

```
zed-agent-hive/
├── extension.toml      # Zed extension manifest
├── Cargo.toml          # Rust dependencies
├── src/
│   ├── lib.rs          # Extension entry point
│   ├── mcp/            # MCP protocol types
│   ├── mcp_server.rs   # Server implementation
│   ├── tools/          # Tool handlers
│   ├── hive/           # Core Hive operations
│   │   ├── feature.rs
│   │   ├── plan.rs
│   │   ├── task.rs
│   │   ├── worktree.rs
│   │   ├── merge.rs
│   │   ├── context.rs
│   │   ├── skill.rs
│   │   └── status.rs
│   └── utils/          # Path utilities
├── icon.svg            # Extension icon
├── LICENSE             # AGPL-3.0
└── README.md
```

## Publishing

To publish to the Zed extension registry:

1. Fork [zed-industries/extensions](https://github.com/zed-industries/extensions)
2. Add as submodule: `git submodule add <repo-url> extensions/agent-hive`
3. Update `extensions.toml`:
   ```toml
   [agent-hive]
   submodule = "extensions/agent-hive"
   version = "0.1.0"
   ```
4. Open a pull request

## Related Projects

- [Agent Hive](https://github.com/tctinh/agent-hive) — Main project with VS Code extension
- [OpenCode](https://opencode.ai) — AI coding CLI with Hive plugin
- [Zed](https://zed.dev) — High-performance code editor

## License

AGPL-3.0 — See [LICENSE](LICENSE) for details.

## Contributing

Contributions welcome! Please read the contributing guidelines first.

---

**Stop vibing. Start hiving.** 🐝
