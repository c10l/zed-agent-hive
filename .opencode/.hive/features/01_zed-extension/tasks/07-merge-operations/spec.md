# Task: 07-merge-operations

## Feature: zed-extension

## Dependencies

- **6. Git Worktree Operations** (06-git-worktree-operations)

## Plan Section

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

## Task Type

modification
