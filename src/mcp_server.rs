//! MCP Server Implementation
//! 
//! Handles JSON-RPC communication for Model Context Protocol

mod mcp;
mod tools;

use std::io::{self, BufRead, Write};

use anyhow::Result;
use serde_json::Value;

use crate::mcp::{
    CallToolParams, CallToolResult, InitializeParams, InitializeResult,
    Implementation, JsonRpcError, JsonRpcRequest, JsonRpcResponse, ListToolsResult,
    ServerCapabilities, ToolsCapabilities, INVALID_PARAMS, METHOD_NOT_FOUND,
};
use crate::mcp::get_all_tools;
use crate::tools::execute_tool;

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

        // Execute the tool using the handlers module
        let result = execute_tool(&params.name, params.arguments);

        Ok(serde_json::to_value(result)?)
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
