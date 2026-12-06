#!/usr/bin/env python3
"""MCP protocol smoke test for tastemcp — exercises the stdio transport
end-to-end: initialize, list all three capabilities, call every tool family.

Usage: python3 tests/mcp_smoke.py [path-to-tastemcp-binary]
"""
import json
import subprocess
import sys

BINARY = sys.argv[1] if len(sys.argv) > 1 else "target/release/tastemcp"

proc = subprocess.Popen(
    [BINARY],
    stdin=subprocess.PIPE,
    stdout=subprocess.PIPE,
    stderr=subprocess.DEVNULL,
    text=True,
)

counter = 0
results = {}


def send(method, params=None, notify=False):
    global counter
    msg = {"jsonrpc": "2.0", "method": method}
    if not notify:
        counter += 1
        msg["id"] = counter
    if params is not None:
        msg["params"] = params
    proc.stdin.write(json.dumps(msg) + "\n")
    proc.stdin.flush()
    return msg.get("id")


def read_until(rid):
    while rid not in results:
        line = proc.stdout.readline()
        if not line:
            raise RuntimeError(f"server closed before answering id={rid}")
        msg = json.loads(line)
        if "id" in msg and "result" in msg:
            results[msg["id"]] = msg["result"]
        elif "id" in msg and "error" in msg:
            results[msg["id"]] = {"__error__": msg["error"]}
    return results[rid]


def call(method, params=None):
    return read_until(send(method, params))


failures = []


def check(name, cond, detail=""):
    print(("PASS  " if cond else "FAIL  ") + name + (f"  — {detail}" if detail and not cond else ""))
    if not cond:
        failures.append((name, detail))


# 1. lifecycle
rid = send("initialize", {
    "protocolVersion": "2025-11-25",
    "capabilities": {},
    "clientInfo": {"name": "smoke", "version": "0"},
})
init = read_until(rid)
check("initialize", init.get("serverInfo", {}).get("name") == "tastemcp", json.dumps(init)[:200])
check("initialize version", init.get("serverInfo", {}).get("version") == "0.1.0", json.dumps(init.get("serverInfo", {})))
send("notifications/initialized", notify=True)

caps = init.get("capabilities", {})
check("capabilities.tools", "tools" in caps, json.dumps(caps))
check("capabilities.prompts", "prompts" in caps, json.dumps(caps))
check("capabilities.resources", "resources" in caps, json.dumps(caps))

# 2. listings
tools = call("tools/list", {}).get("tools", [])
prompts = call("prompts/list", {}).get("prompts", [])
resources = call("resources/list", {}).get("resources", [])
check("tools/list ≥ 8", len(tools) >= 8, f"got {len(tools)}")
check("prompts/list == 21", len(prompts) == 21, f"got {len(prompts)}")
check("resources/list ≥ 24", len(resources) >= 24, f"got {len(resources)}")
names = {t["name"] for t in tools}
check("audit_animations exposed", "audit_animations" in names, str(sorted(names)))
check("emit_tokens exposed", "emit_tokens" in names, "")


def tool(name, args):
    r = call("tools/call", {"name": name, "arguments": args})
    if "__error__" in r:
        return {"__error__": r["__error__"]}
    blocks = r.get("content", [])
    return {"text": "\n".join(b.get("text", "") for b in blocks), "raw": r}


# 3. knowledge layer
r = tool("route", {"intent": "animate a modal entrance transition"})
check("route ranks animate", "animate" in r["text"], r["text"][:200])

r = tool("get_skill", {"name": "animate", "section": "Easing and duration"})
check("get_skill slices section", "cubic-bezier(0.23, 1, 0.32, 1)" in r["text"] and "Build Sequence" not in r["text"], r["text"][:300])

r = tool("get_skill", {"name": "animate"})
check("get_skill full strips ceremony", "respond only with" not in r["text"], r["text"][:200])

r = tool("search_skills", {"query": "overshootClamping"})
check("search finds deep ref", "animate-expo" in r["text"], r["text"][:200])

# 4. token service
r = tool("get_tokens", {"element": "toast"})
check("get_tokens budget toast 400ms", '"max_ms": 400' in r["text"].replace(" ", "").replace("\n", "").replace('":', '": ') or '400' in r["text"], r["text"][:300])

r = tool("emit_tokens", {"format": "css"})
check("emit_tokens css", "--ease-out: cubic-bezier(0.23, 1, 0.32, 1)" in r["text"], r["text"][:300])

r = tool("emit_tokens", {"format": "react-native"})
check("emit_tokens rn", "EASE_SHEET" in r["text"], r["text"][:200])

# 5. rule engine
bad_code = ".a { transition: all 500ms ease-in; transform: scale(0); }"
r = tool("audit_animations", {"code": bad_code, "path": "bad.css"})
for rule in ["TM001", "TM004", "TM006", "TM017"]:
    check(f"audit catches {rule}", rule in r["text"], r["text"][:400])

bad_props = ".b { transition: width 500ms cubic-bezier(0.4, 0, 0.2, 1); }"
r = tool("audit_animations", {"code": bad_props, "path": "bad2.css"})
for rule in ["TM003", "TM004", "TM018"]:
    check(f"audit catches {rule}", rule in r["text"], r["text"][:400])

r = tool("audit_report", {"code": bad_code, "path": "bad.css"})
parsed = json.loads(r["text"])
check("audit_report json", parsed.get("files") == ["bad.css"] and len(parsed.get("findings", [])) >= 5, r["text"][:300])

good_code = (
    ".a { transition: transform 150ms cubic-bezier(0.23, 1, 0.32, 1), opacity 150ms cubic-bezier(0.23, 1, 0.32, 1); }\n"
    "@media (prefers-reduced-motion: reduce) { .a { transition: opacity 200ms ease; } }\n"
    "@media (hover: hover) and (pointer: fine) { .a:hover { opacity: 0.8; } }"
)
r = tool("audit_animations", {"code": good_code, "path": "good.css"})
check("clean code passes", "clean" in r["text"], r["text"][:300])

# 6. prompts + resources
p = call("prompts/get", {"name": "animate", "arguments": {"task": "sidebar collapse"}})
body = p.get("messages", [{}])[0].get("content", {}).get("text", "")
check("prompt workflow card", "audit_animations" in body and "sidebar collapse" in body, body[:200])

res = call("resources/read", {"uri": "skill://review-animations/STANDARDS.md"})
text = res.get("contents", [{}])[0].get("text", "")
check("resource ref doc", "300ms" in text, text[:200])

res = call("resources/read", {"uri": "rules://catalog"})
text = res.get("contents", [{}])[0].get("text", "")
check("resource rule catalog", "TM072" in text, text[:200])

proc.terminate()
print()
if failures:
    print(f"{len(failures)} FAILURES")
    sys.exit(1)
print("ALL SMOKE TESTS PASSED")
