# Task: 01-extension-scaffold

## Feature: zed-extension

## Dependencies

_None_

## Plan Section

### 1. Extension Scaffold
**Depends on:** none

Create the basic Zed extension structure with manifest and Rust project setup.

**Files:**
- Create: `extension.toml` - Extension manifest with MCP server registration
- Create: `Cargo.toml` - Rust project with zed_extension_api, serde, tokio, git2 dependencies
- Create: `src/lib.rs` - Extension entry point with registration macro
- Create: `LICENSE` - AGPLv3 license text
- Create: `README.md` - Basic documentation

**What:**
- Define extension ID, name, version in extension.toml
- Register MCP context server in manifest
- Set up Cargo.toml with required dependencies
- Implement empty Extension trait to verify compilation

**Verify:** `cargo build --release` compiles without errors

## Task Type

greenfield
