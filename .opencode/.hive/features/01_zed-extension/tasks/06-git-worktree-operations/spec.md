# Task: 06-git-worktree-operations

## Feature: zed-extension

## Dependencies

- **4. Core Hive Operations - Task & Status** (04-core-hive-operations---task--status)

## Plan Section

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

## Task Type

greenfield
