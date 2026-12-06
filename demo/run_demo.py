#!/usr/bin/env python3
"""Before/after demo driver for tastemcp.

Speaks MCP over stdio to a tastemcp binary and prints the just-in-time flow
side by side with what the prose-skill flow cost.

Usage: python3 demo/run_demo.py [path-to-binary]
"""
import json
import subprocess
import sys

BINARY = sys.argv[1] if len(sys.argv) > 1 else "target/release/tastemcp"

proc = subprocess.Popen([BINARY], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                        stderr=subprocess.DEVNULL, text=True)
seq = 0
pending = {}


def rpc(method, params=None):
    global seq
    seq += 1
    msg = {"jsonrpc": "2.0", "id": seq, "method": method}
    if params is not None:
        msg["params"] = params
    proc.stdin.write(json.dumps(msg) + "\n")
    proc.stdin.flush()
    while seq not in pending:
        line = proc.stdout.readline()
        if not line:
            raise RuntimeError("server closed")
        m = json.loads(line)
        if "id" in m and ("result" in m or "error" in m):
            pending[m["id"]] = m["result"] if "result" in m else {"__error__": m["error"]}
    return pending[seq]


rpc("initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                   "clientInfo": {"name": "demo", "version": "0"}})
proc.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
proc.stdin.flush()


def tool(name, args):
    r = rpc("tools/call", {"name": name, "arguments": args})
    return "\n".join(b.get("text", "") for b in r.get("content", []))


def show(title, text, max_lines=28):
    lines = text.splitlines()
    print(f"\n### {title}  ({len(lines)} lines, {len(text)} bytes)")
    for line in lines[:max_lines]:
        print("  " + line)
    if len(lines) > max_lines:
        print(f"  … {len(lines) - max_lines} more lines")


print("=" * 72)
print("STEP 1 — route: which knowledge applies?")
show("route('make a dropdown appear with a nice animation')",
     tool("route", {"intent": "make a dropdown appear with a nice animation"}), 10)

print("\n" + "=" * 72)
print("STEP 2 — just-in-time knowledge: one table, not the whole skill")
show("get_skill('animate', section: 'Easing and duration')",
     tool("get_skill", {"name": "animate", "section": "Easing and duration"}), 22)

print("\n" + "=" * 72)
print("STEP 3 — values are queried, not remembered")
show("get_tokens(element: 'dropdown')",
     tool("get_tokens", {"element": "dropdown"}), 30)

print("\n" + "=" * 72)
print("STEP 4 — the output is checked, not hoped for")
slop = open("demo/slop.css").read()
show("audit_animations(demo/slop.css)",
     tool("audit_animations", {"code": slop, "path": "demo/slop.css"}), 40)

proc.terminate()
