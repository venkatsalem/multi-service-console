import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, "..");
const args = new Set(process.argv.slice(2));
const keepRust = args.has("--keep-rust");

const dirs = ["dist", "dist-electron", "release"];
if (!keepRust) {
  dirs.push(path.join("src-tauri", "target"));
}

let removed = 0;
for (const rel of dirs) {
  const full = path.join(rootDir, rel);
  if (fs.existsSync(full)) {
    console.log(`Removing ${rel}...`);
    fs.rmSync(full, { recursive: true, force: true });
    removed++;
  }
}

if (removed === 0) {
  console.log("Nothing to clean.");
} else {
  console.log(`Cleaned ${removed} build directory(s).`);
}
