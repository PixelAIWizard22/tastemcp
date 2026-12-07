use std::path::PathBuf;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        // `tastemcp film …` — the code-made film engine
        Some("film") => tastemcp::film::cli(&args[1..]),
        // `tastemcp mcp-install [opencode|claude|cursor|zed|json]` — write the
        // client's MCP registration for it (one command, zero copy-paste).
        Some("mcp-install") => {
            let client = args.get(1).map(String::as_str).unwrap_or("json");
            let print_only = args.iter().any(|a| a == "--print");
            let binary = if args.iter().any(|a| a == "--name") {
                "tastemcp".to_string()
            } else {
                tastemcp::clients::self_binary()
            };
            match tastemcp::clients::install(client, &binary, print_only) {
                Ok(msg) => {
                    println!("{msg}");
                    Ok(())
                }
                Err(e) => anyhow::bail!(e),
            }
        }
        // `tastemcp audit [paths...] [--json] [--strict]` — rule engine over files
        Some("audit") => {
            let mut paths: Vec<std::path::PathBuf> = Vec::new();
            let mut json_out = false;
            let mut strict = false;
            let mut fail_on = "error".to_string();
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--json" => json_out = true,
                    "--strict" => strict = true,
                    "--fail-on" => {
                        if let Some(v) = args.get(i + 1) { fail_on = v.clone(); i += 1; }
                    }
                    other => paths.push(std::path::PathBuf::from(other)),
                }
                i += 1;
            }
            if paths.is_empty() {
                paths.push(std::path::PathBuf::from("src"));
            }
            let report = tastemcp::rules::audit_paths(&paths, strict);
            if json_out {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "files": report.files.len(),
                    "findings": report.findings,
                    "counts": report.counts,
                }))?);
            } else {
                println!("tastemcp audit — {} file(s), {} finding(s)", report.files.len(), report.findings.len());
                for f in &report.findings {
                    println!("{} [{}:{}] {}:{} — {}", f.severity.tag(), f.rule, f.severity.as_str(), f.path, f.line, f.message);
                }
            }
            // CI gate: exit 1 when the threshold is crossed (--fail-on error|warn|off)
            let blocking = report.findings.iter().any(|f| match fail_on.as_str() {
                "off" => false,
                "warn" => true,
                _ => f.severity == tastemcp::rules::Severity::Error,
            });
            if blocking {
                eprintln!("tastemcp audit: failing (fail-on: {fail_on})");
                std::process::exit(1);
            }
            Ok(())
        }
        // `tastemcp tokens [category]` — the resolved token catalog (incl. project overrides)
        Some("tokens") => {
            let cat = args.get(1).map(String::as_str);
            let v = tastemcp::tokens::query(cat, None, None);
            println!("{}", serde_json::to_string_pretty(&v)?);
            println!("\nproject tokens: {} (set TASTEMCP_TOKENS or add ./tastemcp.toml to extend)",
                tastemcp::tokens::project().source);
            Ok(())
        }
        // `tastemcp scan <path…>` — run the infection scanner over files or folders.
        Some("scan") => {
            let paths: Vec<PathBuf> = args[1..]
                .iter()
                .map(PathBuf::from)
                .collect();
            let paths = if paths.is_empty() {
                vec![PathBuf::from(".")]
            } else {
                paths
            };
            let mut files = 0;
            let mut findings = Vec::new();
            for p in &paths {
                let (f, mut v) = tastemcp::safety::scan_path(p);
                files += f;
                findings.append(&mut v);
            }
            findings.sort_by_key(|f| (f.path.clone(), f.line));
            println!("tastemcp scan — {files} file(s), {} finding(s)\n", findings.len());
            for f in &findings {
                println!(
                    "{} [{}:{}] {} {}:{} — {}\n    → {}",
                    f.severity.tag(),
                    f.rule,
                    f.severity.as_str(),
                    f.category,
                    f.path,
                    f.line,
                    f.message,
                    f.guidance
                );
            }
            let errors = findings
                .iter()
                .filter(|f| f.severity == tastemcp::safety::Severity::Error)
                .count();
            if findings.is_empty() {
                println!("clean — no infection patterns found");
            } else {
                println!("\n{errors} error-level finding(s). Treat flagged files as hostile.");
            }
            std::process::exit(if errors > 0 { 1 } else { 0 });
        }
        // default: run the MCP server on stdio
        _ => tastemcp::server::run().await,
    }
}
