# Task: 05-core-hive-operations---context--skills

## Feature: zed-extension

## Dependencies

- **3. Core Hive Operations - Feature & Plan** (03-core-hive-operations---feature--plan)

## Plan Section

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

## Task Type

greenfield
