# Task: 03-core-hive-operations---feature--plan

## Feature: zed-extension

## Dependencies

- **1. Extension Scaffold** (01-extension-scaffold)

## Plan Section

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

## Task Type

greenfield
