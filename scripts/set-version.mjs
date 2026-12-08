// Set GitCraft's version in Cargo.toml ([workspace.package]) and Cargo.lock, for locked builds.
// Usage: node scripts/set-version.mjs 0.2.0
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const version = process.argv[2];
if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version ?? "")) {
  console.error("Give a version like 0.2.0");
  process.exit(1);
}
const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const cargo = join(root, "Cargo.toml");
const text = readFileSync(cargo, "utf8");
const workspace = /(^\[workspace\.package\]\r?\n(?:[^[\r\n][^\r\n]*\r?\n)*?version = ")[^"\r\n]+/m;
if (!workspace.test(text)) throw new Error("Missing [workspace.package] version in Cargo.toml");

const lock = join(root, "Cargo.lock");
const originalLock = readFileSync(lock, "utf8");
writeFileSync(cargo, text.replace(workspace, (_, start) => start + version));
try {
  // Cargo resolves inherited versions without touching the lockfile in this mode.
  const metadata = JSON.parse(execFileSync("cargo", ["metadata", "--no-deps", "--locked", "--format-version", "1"], {
    cwd: root,
    encoding: "utf8",
  }));
  let lockText = originalLock;
  for (const member of metadata.packages) {
    const entry = new RegExp(
      '(^\\[\\[package\\]\\]\\r?\\nname = "' + member.name + '"\\r?\\nversion = ")[^"\\r\\n]+("\\r?\\n)(?!source = )',
      "m",
    );
    if (!entry.test(lockText)) throw new Error("Missing workspace package in Cargo.lock: " + member.name);
    lockText = lockText.replace(entry, (_, start, end) => start + member.version + end);
  }
  writeFileSync(lock, lockText);
} catch (error) {
  writeFileSync(cargo, text);
  throw error;
}

console.log("Version set to " + version + ".");
