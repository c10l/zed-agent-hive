# Task: 04-core-hive-operations---task--status

## Feature: zed-extension

## Dependencies

- **3. Core Hive Operations - Feature & Plan** (03-core-hive-operations---feature--plan)

## Plan Section

### 4. Core Hive Operations - Task & Status
**Depends on:** 3

Port task management and status operations.

**Files:**
- Create: `src/hive/task.rs` - Task synchronization and updates
- Create: `src/hive/status.rs` - hive_status tool implementation

**What:**
- `TaskService::sync(feature)` - Parses plan.md

## Task Type

greenfield
