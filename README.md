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

### From Zed Extensions (Coming Soon)

1. Open Zed
2. Run `zed: extensions` command
3. Search for "Agent Hive"
4. Click Install

### From Source

1. Clone this repository
2. Run `cargo build --release`
3. In Zed, run `zed: install dev extension` and select this directory

## Features

### MCP Tools

The extension provides 18 MCP tools for Hive operations:

| Category | Tools |
|----------|-------|
| **Feature** | `hive_feature_create`, `hive_feature_complete` |
| **Plan** | `hive_plan_write`, `hive_plan_read`, `hive_plan_approve` |
| **Task** | `hive_tasks_sync`, `hive_task_create`, `hive_task_update` |
| **Worktree** | `hive_worktree_start`, `hive_worktree_commit`, `hive_worktree_discard` |
| **Merge** | `hive_merge` |
| **Context** | `hive_context_write` |
| **Status** | `hive_status` |
| **AGENTS.md** | `hive_agents_md` |
| **Skills** | `hive_skill` |

### Slash Commands

Quick actions in Zed's Assistant Panel:

- `/hive-status` — Show current feature and task status
- `/hive-feature <name>` — Create a new feature
- `/hive-plan <read|approve>` — Read or approve the current plan
- `/hive-task <list|start|complete> [task]` — Manage tasks

## Usage

1. **Create a feature**: `/hive-feature my-feature`
2. **Write a plan**: Use the `hive_plan_write` MCP tool
3. **Review**: Open `.hive/features/my-feature/plan.md`
4. **Approve**: `/hive-plan approve`
5. **Execute**: Sync tasks and start working

## Project Structure

```
.hive/
├── features/
│   └── 01_my-feature/
│       ├── feature.json     # Feature metadata
│       ├── plan.md          # Human-facing plan
│       ├── tasks/           # Task folders
│       └── context/         # Persistent knowledge
└── worktrees/               # Isolated git worktrees
```

## Requirements

- Zed v0.160.0 or later
- Git (for worktree operations)
- A project with `.hive/` directory

## Related Projects

- [Agent Hive](https://github.com/tctinh/agent-hive) — Main project with VS Code extension
- [OpenCode](https://opencode.ai) — AI coding CLI with Hive plugin

## License

AGPL-3.0 — See [LICENSE](LICENSE) for details.

---

**Stop vibing. Start hiving.** 🐝
