use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use rmcp::{model::{CallToolRequestParams, ClientConfig}, transport::{StreamableHttpClientTransport, TokioChildProcess}, ClientServiceExt, ServiceExt};
use serde_json::{Map, Value};
use std::{ffi::OsString, process::Stdio};
use tokio::process::Command;

#[derive(Debug, Parser)]
#[command(name="aether-mcp-hub", about="Generic MCP client for external MCP servers")]
struct Cli { #[command(subcommand)] action: Action }
#[derive(Debug, Subcommand)]
enum Action {
    ListStdio { #[arg(long)] program: String, #[arg(long="arg", allow_hyphen_values=true)] args: Vec<OsString> },
    CallStdio { #[arg(long)] program: String, #[arg(long="arg", allow_hyphen_values=true)] args: Vec<OsString>, #[arg(long)] tool: String, #[arg(long, default_value="{}")] arguments: String, #[arg(long)] approve: bool },
    ListHttp { endpoint: String },
    CallHttp { endpoint: String, #[arg(long)] tool: String, #[arg(long, default_value="{}")] arguments: String, #[arg(long)] approve: bool },
}
fn parse_args(raw: &str) -> Result<Map<String, Value>> {
    serde_json::from_str::<Value>(raw)?.as_object().cloned().ok_or_else(|| anyhow::anyhow!("arguments must be a JSON object"))
}
fn approve(ok: bool) -> Result<()> { if !ok { bail!("tool execution blocked; inspect and re-run with --approve"); } Ok(()) }
fn validate_endpoint(s: &str) -> Result<()> {
    let u=url::Url::parse(s)?;
    if !matches!(u.scheme(), "http"|"https") || u.host_str().is_none() { bail!("MCP endpoint must be http(s) with a host"); }
    Ok(())
}
async fn stdio_client(program:String,args:Vec<OsString>) -> Result<rmcp::service::RunningService<rmcp::RoleClient, rmcp::service::Service<RoleClient>>> {
    let mut cmd=Command::new(&program); cmd.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
    let transport=TokioChildProcess::new(cmd).with_context(||format!("cannot launch MCP server: {program}"))?;
    Ok(( ).serve(transport).await?)
}
use rmcp::RoleClient;
async fn run() -> Result<()> {
    match Cli::parse().action {
        Action::ListStdio{program,args} => { let c=stdio_client(program,args).await?; println!("{}",serde_json::to_string_pretty(&c.list_all_tools().await?)?); c.cancel().await?; }
        Action::CallStdio{program,args,tool,arguments,approve:ok} => { approve(ok)?; let a=parse_args(&arguments)?; let c=stdio_client(program,args).await?; let r=c.call_tool(CallToolRequestParams::new(tool).with_arguments(a)).await?; println!("{}",serde_json::to_string_pretty(&r)?); c.cancel().await?; }
        Action::ListHttp{endpoint} => { validate_endpoint(&endpoint)?; let c=ClientConfig::default().serve(StreamableHttpClientTransport::from_uri(endpoint)).await?; println!("{}",serde_json::to_string_pretty(&c.list_all_tools().await?)?); c.cancel().await?; }
        Action::CallHttp{endpoint,tool,arguments,approve:ok} => { approve(ok)?; validate_endpoint(&endpoint)?; let a=parse_args(&arguments)?; let c=ClientConfig::default().serve(StreamableHttpClientTransport::from_uri(endpoint)).await?; let r=c.call_tool(CallToolRequestParams::new(tool).with_arguments(a)).await?; println!("{}",serde_json::to_string_pretty(&r)?); c.cancel().await?; }
    }
    Ok(())
}
#[tokio::main] async fn main() -> Result<()> { run().await }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_non_object_arguments(){ assert!(parse_args("[1,2]").is_err()); assert!(parse_args("{}").is_ok()); }
    #[test] fn rejects_file_transport(){ assert!(validate_endpoint("file:///tmp/mcp").is_err()); }
    #[test] fn requires_explicit_approval(){ assert!(approve(false).is_err()); assert!(approve(true).is_ok()); }
}
