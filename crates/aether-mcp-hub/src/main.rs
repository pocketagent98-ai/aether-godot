use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use rmcp::{
    model::{CallToolRequestParams, ClientConfig},
    transport::{StreamableHttpClientTransport, TokioChildProcess},
    ClientServiceExt, ServiceExt,
};
use serde_json::{Map, Value};
use std::{ffi::OsString, process::Stdio};
use tokio::process::Command;

#[derive(Debug, Parser)]
#[command(name = "aether-mcp-hub", about = "Generic MCP client for external MCP servers")]
struct Cli {
    #[command(subcommand)]
    action: Action,
}

#[derive(Debug, Subcommand)]
enum Action {
    ListStdio {
        #[arg(long)] program: String,
        #[arg(long = "arg", allow_hyphen_values = true)] args: Vec<OsString>,
    },
    CallStdio {
        #[arg(long)] program: String,
        #[arg(long = "arg", allow_hyphen_values = true)] args: Vec<OsString>,
        #[arg(long)] tool: String,
        #[arg(long, default_value = "{}")] arguments: String,
        #[arg(long)] approve: bool,
    },
    ListHttp { endpoint: String },
    CallHttp {
        endpoint: String,
        #[arg(long)] tool: String,
        #[arg(long, default_value = "{}")] arguments: String,
        #[arg(long)] approve: bool,
    },
}

fn parse_args(raw: &str) -> Result<Map<String, Value>> {
    serde_json::from_str::<Value>(raw)?
        .as_object()
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("arguments must be a JSON object"))
}

fn require_approval(approved: bool) -> Result<()> {
    if !approved {
        bail!("external MCP tool execution blocked; inspect and re-run with --approve");
    }
    Ok(())
}

fn validate_endpoint(endpoint: &str) -> Result<()> {
    let parsed = url::Url::parse(endpoint)?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        bail!("MCP endpoint must use http(s) and include a host");
    }
    Ok(())
}

async fn run() -> Result<()> {
    match Cli::parse().action {
        Action::ListStdio { program, args } => {
            let mut command = Command::new(&program);
            command.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
            let transport = TokioChildProcess::new(command)?;
            let client = ().serve(transport).await?;
            println!("{}", serde_json::to_string_pretty(&client.list_all_tools().await?)?);
            client.cancel().await?;
        }
        Action::CallStdio { program, args, tool, arguments, approve } => {
            require_approval(approve)?;
            let arguments = parse_args(&arguments)?;
            let mut command = Command::new(&program);
            command.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
            let transport = TokioChildProcess::new(command)?;
            let client = ().serve(transport).await?;
            let result = client.call_tool(CallToolRequestParams::new(tool).with_arguments(arguments)).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
            client.cancel().await?;
        }
        Action::ListHttp { endpoint } => {
            validate_endpoint(&endpoint)?;
            let transport = StreamableHttpClientTransport::from_uri(endpoint);
            let client = ClientConfig::default().serve(transport).await?;
            println!("{}", serde_json::to_string_pretty(&client.list_all_tools().await?)?);
            client.cancel().await?;
        }
        Action::CallHttp { endpoint, tool, arguments, approve } => {
            require_approval(approve)?;
            validate_endpoint(&endpoint)?;
            let arguments = parse_args(&arguments)?;
            let transport = StreamableHttpClientTransport::from_uri(endpoint);
            let client = ClientConfig::default().serve(transport).await?;
            let result = client.call_tool(CallToolRequestParams::new(tool).with_arguments(arguments)).await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
            client.cancel().await?;
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> { run().await }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accepts_json_object_arguments() {
        assert!(parse_args(r#"{"radius": 2}"#).is_ok());
        assert!(parse_args("[1,2]").is_err());
        assert!(parse_args("null").is_err());
    }

    #[test]
    fn rejects_non_http_transports() {
        assert!(validate_endpoint("file:///tmp/mcp").is_err());
        assert!(validate_endpoint("https://localhost/mcp").is_ok());
    }

    #[test]
    fn requires_explicit_tool_approval() {
        assert!(require_approval(false).is_err());
        assert!(require_approval(true).is_ok());
    }
}
