# Zed Extension for Agent Hive

## At a Glance

**Goal:** Create a Zed extension that provides Agent Hive integration for Zed's AI Assistant Panel, enabling plan-first development workflows similar to the existing VS Code extension.

**Tech Stack:** Rust + zed_extension_api + MCP Server

**Key Integration Points:**
- MCP Server (18 Hive tools)
- Slash Commands (quick actions)

## Workstreams

| Workstream | Tasks | Description |
|------------|-------|-------------|
| **Infrastructure** | 1, 2, 11 | Extension scaffold, MCP foundation, icon |
| **Core Operations** | 3, 4, 5 | Feature, plan, task, context, skills |
| **Git Integration** | 6, 7 | Worktree and merge operations |
| **MCP Tools** | 8 | Wire all operations to MCP handlers |
| **UX** | 9, 10 | Slash commands with completions |
| **Polish** | 12 | Documentation and publishing |

## Task Dependencies

```
1 (Scaffold) ──┬── 2 (MCP Foundation)
               ├── 3 (Feature/Plan)
               └── 11 (Icon)
                       
3 ──┬── 4 (Task/Status)
    ├── 5 (Context/Skills)
    │
4 ──┴── 6 (Worktree) ── 7 (Merge)

4,5,6,7 ────── 8 (MCP Tools)

4 ──────────── 9 (Slash Commands) ── 10 (Completions)

8, 10 ──────── 12 (Documentation)
```

## Revision History

| Date | Version | Changes |
|------|---------|---------|
| 2026-03-25 | v1 | Initial plan approved |