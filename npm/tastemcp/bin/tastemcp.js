#!/usr/bin/env node
// npx shim: downloads the matching static tastemcp binary from GitHub Releases
// (cached in ~/.cache/tastemcp) and execs it. The package itself has zero
// dependencies — Node's stdlib only.
const { createWriteStream, existsSync, mkdirSync, chmodSync } = require("fs");
const https = require("https");
const os = require("os");
const path = require("path");
const { spawn } = require("child_process");

const REPO = "PixelAIWizard22/tastemcp";
const VERSION = require("../package.json").version;

function target() {
  const p = `${process.platform}-${process.arch}`;
  const map = {
    "darwin-arm64": "aarch64-apple-darwin",
    "darwin-x64": "x86_64-apple-darwin",
    "linux-x64": "x86_64-unknown-linux-musl",
    "linux-arm64": "aarch64-unknown-linux-musl",
    "win32-x64": "x86_64-pc-windows-msvc",
  };
  if (!map[p]) throw new Error(`tastemcp: unsupported platform ${p}`);
  return map[p];
}

function fetchTo(url, dest, redirects = 3) {
  return new Promise((resolve, reject) => {
    https.get(url, (res) => {
      if ([301, 302, 303, 307, 308].includes(res.statusCode) && res.headers.location) {
        if (!redirects) return reject(new Error("too many redirects"));
        return resolve(fetchTo(res.headers.location, dest, redirects - 1));
      }
      if (res.statusCode !== 200) return reject(new Error(`GET ${url} → ${res.statusCode}`));
      const out = createWriteStream(dest);
      res.pipe(out);
      out.on("finish", () => out.close(resolve));
      out.on("error", reject);
    }).on("error", reject);
  });
}

(async () => {
  const t = target();
  const dir = path.join(os.homedir(), ".cache", "tastemcp", VERSION);
  const exe = path.join(dir, process.platform === "win32" ? "tastemcp.exe" : "tastemcp");
  if (!existsSync(exe)) {
    mkdirSync(dir, { recursive: true });
    const url = `https://github.com/${REPO}/releases/download/v${VERSION}/tastemcp-${t}`;
    process.stderr.write(`tastemcp: fetching ${url}\n`);
    // bare binary; fall back to the tar.gz name used for unix archives
    try {
      await fetchTo(url, exe);
    } catch {
      throw new Error(`could not download the binary — install manually: https://github.com/${REPO}#install`);
    }
    chmodSync(exe, 0o755);
  }
  const child = spawn(exe, process.argv.slice(2), { stdio: "inherit" });
  child.on("exit", (code) => process.exit(code ?? 0));
})();
