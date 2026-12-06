//! `tastemcp mcp-install` — zero-touch MCP registration.
//!
//! The point of "no dependency installation" is that setup is ONE command with
//! the binary you already have: `tastemcp mcp-install opencode` writes the
//! client's config (with a backup), no Node/Python/Rust/copy-paste required.
//! `tastemcp mcp-install json` prints the snippet for anything else.

use serde_json::{Value, json};
use std::path::PathBuf;

pub static CLIENTS: &[(&str, &str)] = &[
    ("opencode", "~/.config/opencode/opencode.json → mcp.servers"),
    ("claude", "~/.claude.json → mcpServers"),
    ("cursor", "~/.cursor/mcp.json → mcpServers"),
    ("zed", "~/.config/zed/settings.json → context_servers"),
    ("json", "print the registration snippet only"),
];

/// Where the registration lands, and in which shape.
enum Shape {
    /// opencode: `mcp.servers.<name>` with a local-command object.
    OpenCode,
    /// claude/cursor: `mcpServers.<name>` command + args.
    Command,
    /// zed: `context_servers.<name>` command + args + env.
    Zed,
}

fn shape(client: &str) -> Option<Shape> {
    match client {
        "opencode" => Some(Shape::OpenCode),
        "claude" | "cursor" => Some(Shape::Command),
        "zed" => Some(Shape::Zed),
        _ => None,
    }
}

fn config_path(client: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let home = PathBuf::from(home);
    let p = match client {
        "opencode" => home.join(".config/opencode/opencode.json"),
        "claude" => home.join(".claude.json"),
        "cursor" => home.join(".cursor/mcp.json"),
        "zed" => home.join(".config/zed/settings.json"),
        _ => return None,
    };
    Some(p)
}

/// The registration entry for a client (pure — testable).
pub fn entry(client: &str, binary: &str) -> Option<Value> {
    match shape(client)? {
        Shape::OpenCode => Some(json!({
            "type": "local",
            "command": [binary],
            "description": "Design & animation taste, computable: 95-rule animation linter, motion tokens, skill knowledge, prompt-injection scanner."
        })),
        Shape::Command => Some(json!({ "command": binary, "args": [] })),
        Shape::Zed => Some(json!({ "command": binary, "args": [], "env": {} })),
    }
}

/// Merge the entry into a config document (pure — testable).
pub fn merge(client: &str, mut root: Value, binary: &str) -> Option<Value> {
    let e = entry(client, binary)?;
    if !root.is_object() {
        root = json!({});
    }
    let obj = root.as_object_mut()?;
    match shape(client)? {
        Shape::OpenCode => {
            let mcp = obj.entry("mcp").or_insert_with(|| json!({}));
            if !mcp.is_object() {
                *mcp = json!({});
            }
            let servers = mcp.as_object_mut()?.entry("servers").or_insert_with(|| json!({}));
            servers.as_object_mut()?.insert("tastemcp".into(), e);
        }
        Shape::Command => {
            let servers = obj.entry("mcpServers").or_insert_with(|| json!({}));
            if !servers.is_object() {
                *servers = json!({});
            }
            servers.as_object_mut()?.insert("tastemcp".into(), e);
        }
        Shape::Zed => {
            let servers = obj.entry("context_servers").or_insert_with(|| json!({}));
            if !servers.is_object() {
                *servers = json!({});
            }
            servers.as_object_mut()?.insert("tastemcp".into(), e);
        }
    }
    Some(root)
}

/// Install (or `--print`) the registration. Returns the human-readable result.
pub fn install(client: &str, binary: &str, print_only: bool) -> Result<String, String> {
    if client == "json" {
        let e = entry("claude", binary).ok_or("no entry")?;
        return Ok(format!(
            "# add to your MCP client's config (e.g. opencode.json mcp.servers, claude mcpServers):\n{{\n  \"tastemcp\": {}\n}}",
            serde_json::to_string_pretty(&e).map_err(|e| e.to_string())?
        ));
    }
    if shape(client).is_none() {
        let list: Vec<&str> = CLIENTS.iter().map(|(n, _)| *n).collect();
        return Err(format!("unknown client '{client}' ({})", list.join(" | ")));
    }
    let path = config_path(client).ok_or("cannot resolve HOME")?;
    let snippet = entry(client, binary).ok_or("no entry")?;
    if print_only {
        return Ok(format!(
            "# would write {} → tastemcp:\n{}",
            path.display(),
            serde_json::to_string_pretty(&snippet).map_err(|e| e.to_string())?
        ));
    }

    let root: Value = match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .map_err(|e| format!("{} is not valid JSON ({e}) — fix it or use `mcp-install json`", path.display()))?,
        Err(_) => json!({}),
    };
    let merged = merge(client, root, binary).ok_or("merge failed")?;

    if path.exists() {
        let stamp = chronoless_date();
        let backup = path.with_file_name(format!(
            "{}.bak-tastemcp-{}",
            path.file_name().and_then(|n| n.to_str()).unwrap_or("config"),
            stamp
        ));
        std::fs::copy(&path, &backup)
            .map_err(|e| format!("backup failed: {e}"))?;
        let _ = backup;
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("mkdir: {e}"))?;
    }
    std::fs::write(
        &path,
        serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write: {e}"))?;
    Ok(format!(
        "✓ registered tastemcp in {}\n  binary: {binary}\n  restart the client to pick it up",
        path.display()
    ))
}

/// YYYYMMDD without a date crate.
fn chronoless_date() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .map(|days| format!("{days}"))
        .unwrap_or_else(|_| "today".into())
}

/// The path we register: the running binary's absolute path (so the client
/// needs no PATH setup — zero install friction), falling back to the name.
pub fn self_binary() -> String {
    std::env::current_exe()
        .ok()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "tastemcp".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencode_shape() {
        let root = json!({"mcp": {"servers": {"rea": {"type": "local"}}}});
        let merged = merge("opencode", root, "/usr/bin/tastemcp").unwrap();
        assert_eq!(merged["mcp"]["servers"]["tastemcp"]["command"][0], "/usr/bin/tastemcp");
        // neighbours survive
        assert_eq!(merged["mcp"]["servers"]["rea"]["type"], "local");
    }

    #[test]
    fn claude_and_cursor_shape() {
        for c in ["claude", "cursor"] {
            let merged = merge(c, json!({}), "tastemcp").unwrap();
            assert_eq!(merged["mcpServers"]["tastemcp"]["command"], "tastemcp");
        }
    }

    #[test]
    fn zed_shape_and_missing_sections() {
        let merged = merge("zed", json!({"theme": "one"}), "tastemcp").unwrap();
        assert_eq!(merged["context_servers"]["tastemcp"]["command"], "tastemcp");
        assert_eq!(merged["theme"], "one"); // untouched keys survive
    }

    #[test]
    fn unknown_client_is_rejected() {
        assert!(merge("netscape", json!({}), "x").is_none());
        assert!(install("netscape", "x", true).is_err());
    }
}
