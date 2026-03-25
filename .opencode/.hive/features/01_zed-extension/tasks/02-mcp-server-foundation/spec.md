# Task: 02-mcp-server-foundation

## Feature: zed-extension

## Dependencies

- **1. Extension Scaffold** (01-extension-scaffold)

## Plan Section

### 2. MCP Server Foundation
**Depends on:** 1

Implement the MCP server binary that Zed spawns to communicate with the extension.

**Files:**
- Create: `src/mcp_server.rs` - MCP protocol implementation
- Create: `src/mcp/` - MCP protocol types (request, response, tool definitions)

**What:**
- Implement MCP protocol handshake (initialize, initialized)
- Define tool list response with all 18 Hive tool schemas
- Implement tool call dispatch mechanism
- Handle JSON-RPC message framing (content-length headers)

**References:**
- MCP spec: https://modelcontextprotocol.io/specification
- Zed MCP docs: https://zed.dev/docs/extensions/mcp-extensions

**Verify:** Extension loads in Zed and appears in context servers list

## Task Type

greenfield
