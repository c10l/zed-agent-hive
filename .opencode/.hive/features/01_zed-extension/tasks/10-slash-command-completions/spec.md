# Task: 10-slash-command-completions

## Feature: zed-extension

## Dependencies

- **9. Slash Commands** (09-slash-commands)

## Plan Section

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

## Task Type

modification
