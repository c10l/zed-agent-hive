//! MCP Server Implementation
//! 
//! Handles JSON-RPC communication for Model Context Protocol

mod mcp;

use std::io::{self, BufRead, Write};

use anyhow::Result;
use serde_json::Value;

use crate::mcp::{
    CallToolParams, CallToolResult, Content, InitializeParams, InitializeResult,
    Implementation, JsonRpcError, JsonRpcRequest, JsonRpcResponse, ListToolsResult,
    ServerCapabilities, ToolsCapabilities, INVALID_PARAMS, METHOD_NOT_FOUND,
};
use crate::mcp::get_all_tools;

/// MCP Server state
pub struct McpServer {
    initialized: bool,
}

impl McpServer {
    pub fn new() -> Self {
        Self { initialized: false }
    }

    /// Run the MCP server, reading from stdin and writing to stdout
    pub fn run(&mut self) -> Result<()> {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut stdout = stdout.lock();

        for line in stdin.lock().lines() {
            let line = line?;

            // Parse content-length header if present
            if line.starts_with("Content-Length:") {
                let length: usize = line
                    .split(':')
                    .nth(1)
                    .unwrap_or("0")
                    .trim()
                    .parse()
                    .unwrap_or(0);

                // Read empty line
                let mut empty = String::new();
                io::stdin().read_line(&mut empty)?;

                // Read body
                let mut body = vec![0u8; length];
                io::stdin().read_exact(&mut body)?;
                let body = String::from_utf8(body)?;

                // Process request
                if let Ok(request) = serde_json::from_str::<JsonRpcRequest>(&body) {
                    let response = self.handle_request(request);
                    self.write_response(&mut stdout, &response)?;
                }
            } else if !line.is_empty() {
                // Try to parse as raw JSON (for simpler testing)
                if let Ok(request) = serde_json::from_str::<JsonRpcRequest>(&line) {
                    let response = self.handle_request(request);
                    self.write_response(&mut stdout, &response)?;
                }
            }
        }

        Ok(())
    }

    /// Handle a JSON-RPC request
    fn handle_request(&mut self, request: JsonRpcRequest) -> JsonRpcResponse {
        let result = match request.method.as_str() {
            "initialize" => self.handle_initialize(request.params),
            "notifications/initialized" => {
                self.initialized = true;
                Ok(Value::Null)
            }
            "tools/list" => self.handle_tools_list(),
            "tools/call" => self.handle_tools_call(request.params),
            _ => Err(JsonRpcError {
                code: METHOD_NOT_FOUND,
                message: format!("Method not found: {}", request.method),
                data: None,
            }),
        };

        match result {
            Ok(value) => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id.unwrap_or(RequestId::Null),
                result: Some(value),
                error: None,
            },
            Err(error) => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id.unwrap_or(RequestId::Null),
                result: None,
                error: Some(error),
            },
        }
    }

    /// Handle initialize request
    fn handle_initialize(&mut self, params: Option<Value>) -> Result<Value, JsonRpcError> {
        let _params: InitializeParams = params
            .and_then(|p| serde_json::from_value(p).ok())
            .ok_or_else(|| JsonRpcError {
                code: INVALID_PARAMS,
                message: "Invalid initialize params".to_string(),
                data: None,
            })?;

        let result = InitializeResult {
            protocol_version: "2024-11-05".to_string(),
            capabilities: ServerCapabilities {
                tools: Some(ToolsCapabilities {
                    list_changed: Some(false),
                }),
                ..Default::default()
            },
            server_info: Implementation {
                name: "agent-hive".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            },
            instructions: Some(
                "Agent Hive MCP Server - Plan-first AI development workflow. \
                 Use hive_feature_create to start a new feature, then hive_plan_write to create a plan."
                    .to_string(),
            ),
        };

        Ok(serde_json::to_value(result)?)
    }

    /// Handle tools/list request
    fn handle_tools_list(&self) -> Result<Value, JsonRpcError> {
        let result = ListToolsResult {
            tools: get_all_tools(),
            next_cursor: None,
        };
        Ok(serde_json::to_value(result)?)
    }

    /// Handle tools/call request
    fn handle_tools_call(&self, params: Option<Value>) -> Result<Value, JsonRpcError> {
        let params: CallToolParams = params
            .and_then(|p| serde_json::from_value(p).ok())
            .ok_or_else(|| JsonRpcError {
                code: INVALID_PARAMS,
                message: "Invalid tool call params".to_string(),
                data: None,
            })?;

        let result = self.execute_tool(&params.name, params.arguments);

        Ok(serde_json::to_value(result)?)
    }

    /// Execute a tool by name
    fn execute_tool(
        &self,
        name: &str,
        _arguments: Option<serde_json::Map<String, Value>>,
    ) -> CallToolResult {
        // TODO: Wire up to actual Hive services
        match name {
            "hive_feature_create" => CallToolResult::text(
                "Feature created. Use hive_plan_write to add a plan.",
            ),
            "hive_feature_complete" => CallToolResult::text(
                "Feature marked as completed.",
            ),
            "hive_plan_write" => CallToolResult::text(
                "Plan written. Open plan.md to review, then use hive_plan_approve.",
            ),
            "hive_plan_read" => CallToolResult::text(
                "No plan found. Use hive_plan_write to create one.",
            ),
            "hive_plan_approve" => CallToolResult::text(
                "Plan approved. Use hive_tasks_sync to generate tasks.",
            ),
            "hive_tasks_sync" => CallToolResult::text(
                "Tasks synced from plan.",
            ),
            "hive_task_create" => CallToolResult::text(
                "Task created.",
            ),
            "hive_task_update" => CallToolResult::text(
                "Task updated.",
            ),
            "hive_worktree_start" => CallToolResult::text(
                "Worktree created for task.",
            ),
            "hive_worktree_create" => CallToolResult::text(
                "Resuming blocked task in worktree.",
            ),
            "hive_worktree_commit" => CallToolResult::text(
                "Changes committed. Use hive_merge to integrate.",
            ),
            "hive_worktree_discard" => CallToolResult::text(
                "Worktree discarded.",
            ),
            "hive_merge" => CallToolResult::text(
                "Task branch merged.",
            ),
            "hive_context_write" => CallToolResult::text(
                "Context file written.",
            ),
            "hive_status" => CallToolResult::text(
                "{\"feature\": null, \"tasks\": []}",
            ),
            "hive_agents_md" => CallToolResult::text(
                "AGENTS.md operation completed.",
            ),
            "hive_skill" => CallToolResult::text(
                "Skill loaded.",
            ),
            _ => CallToolResult::error(format!("Unknown tool: {}", name)),
        }
    }

    /// Write a JSON-RPC response with content-length framing
    fn write_response(&self, stdout: &mut impl Write, response: &JsonRpcResponse) -> Result<()> {
        let body = serde_json::to_string(response)?;
        write!(stdout, "Content-Length: {}\r\n\r\n{}", body.len(), body)?;
        stdout.flush()?;
        Ok(())
    }
}

// Import RequestId for use in responses
use crate::mcp::RequestId;

impl From<serde_json::Error> for JsonRpcError {
    fn from(e: serde_json::Error) -> Self {
        JsonRpcError {
            code: INVALID_PARAMS,
            message: e.to_string(),
            data: None,
        }
    }
}
