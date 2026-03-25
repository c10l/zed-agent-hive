# Task: 09-slash-commands

## Feature: zed-extension

## Dependencies

- **4. Core Hive Operations - Task & Status** (04-core-hive-operations---task--status)

## Plan Section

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

## Task Type

modification
