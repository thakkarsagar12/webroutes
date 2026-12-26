use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Result, bail};
use webroutes::Route;

const USAGE: &str = "usage: webroutes <angular-project-dir> [--format table|csv|json]\n       webroutes mcp    (MCP server on stdio, for AI agents)";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("webroutes: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("mcp") {
        return Ok(webroutes::mcp::serve()?);
    }
    let (dir, format) = parse_args(&args)?;
    let (routes, warnings) = webroutes::scan_with_warnings(&dir)?;
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
    let out = match format.as_str() {
        "json" => serde_json::to_string_pretty(&routes)?,
        "csv" => render(&routes, ","),
        _ => render(&routes, " | "),
    };
    println!("{out}");
    Ok(())
}

fn parse_args(args: &[String]) -> Result<(PathBuf, String)> {
    let mut dir = None;
    let mut format = "table".to_string();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--format" => format = it.next().cloned().unwrap_or_default(),
            "-h" | "--help" => bail!("{USAGE}"),
            other => dir = Some(PathBuf::from(other)),
        }
    }
    match (dir, format.as_str()) {
        (Some(d), "table" | "csv" | "json") => Ok((d, format)),
        _ => bail!("{USAGE}"),
    }
}

fn render(routes: &[Route], sep: &str) -> String {
    let header = ["path", "kind", "target", "guards", "source"].join(sep);
    let rows = routes.iter().map(|r| {
        [
            r.path.as_str(),
            r.kind.label(),
            &r.target,
            &r.guards.join(" "),
            &r.source,
        ]
        .join(sep)
    });
    std::iter::once(header)
        .chain(rows)
        .collect::<Vec<_>>()
        .join("\n")
}
