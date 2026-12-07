import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, "..");
const appName = "Multi-Service Console";
const binaryName = "multi-service-console.exe";

const args = new Set(process.argv.slice(2));
const forceBuild = args.has("--build");
const desktopOnly = args.has("--desktop");
const startMenuOnly = args.has("--startmenu") || args.has("--applications");
const createDesktop = !startMenuOnly || desktopOnly;
const createAppMenu = !desktopOnly || startMenuOnly;

function runTauriBuild(extraArgs) {
  const cargoBin = path.join(os.homedir(), ".cargo", "bin");
  const env = {
    ...process.env,
    PATH: cargoBin ? `${cargoBin}${path.delimiter}${process.env.PATH || ""}` : process.env.PATH,
  };

  if (process.env.npm_execpath && /\.[cm]?js$/i.test(process.env.npm_execpath)) {
    execFileSync(
      process.execPath,
      [process.env.npm_execpath, "run", "tauri", "--", "build", ...extraArgs],
      { cwd: rootDir, env, stdio: "inherit" }
    );
  } else {
    execFileSync("npm", ["run", "tauri", "--", "build", ...extraArgs], {
      cwd: rootDir,
      env,
      stdio: "inherit",
      shell: process.platform === "win32",
    });
  }
}

if (process.platform === "win32") {
  const exePath = path.join(rootDir, "src-tauri", "target", "release", binaryName);
  const workingDir = path.dirname(exePath);

  if (forceBuild || !fs.existsSync(exePath)) {
    console.log(`Building ${appName} release binary...`);
    runTauriBuild(["--no-bundle"]);
  }

  if (!fs.existsSync(exePath)) {
    console.error(`Executable not found at: ${exePath}`);
    process.exit(1);
  }

  const iconLocation = `${exePath},0`;
  const targets = [];
  if (createDesktop) {
    targets.push({ label: "Desktop shortcut", folder: "Desktop" });
  }
  if (createAppMenu) {
    targets.push({ label: "Start Menu shortcut", folder: "Programs" });
  }

  const psLines = [
    "$ErrorActionPreference = 'Stop'",
    "$shell = New-Object -ComObject WScript.Shell",
    `$target = '${exePath.replace(/'/g, "''")}'`,
    `$workdir = '${workingDir.replace(/'/g, "''")}'`,
    `$iconLoc = '${iconLocation.replace(/'/g, "''")}'`,
  ];

  for (const { label, folder } of targets) {
    psLines.push(
      `$dir = [Environment]::GetFolderPath('${folder}')`,
      `if ([string]::IsNullOrWhiteSpace($dir)) { throw "Could not resolve folder '${folder}'" }`,
      `$lnk = Join-Path $dir '${appName}.lnk'`,
      "$sc = $shell.CreateShortcut($lnk)",
      "$sc.TargetPath = $target",
      "$sc.WorkingDirectory = $workdir",
      "$sc.IconLocation = $iconLoc",
      `$sc.Description = '${appName}'`,
      "$sc.Save()",
      `Write-Output "${label}: $lnk"`
    );
  }

  const encoded = Buffer.from(psLines.join("\n"), "utf16le").toString("base64");
  execFileSync(
    "powershell.exe",
    ["-NoProfile", "-ExecutionPolicy", "Bypass", "-EncodedCommand", encoded],
    { stdio: "inherit" }
  );
} else if (process.platform === "darwin") {
  const appBundle = path.join(
    rootDir,
    "src-tauri",
    "target",
    "release",
    "bundle",
    "macos",
    `${appName}.app`
  );

  if (forceBuild || !fs.existsSync(appBundle)) {
    console.log(`Building ${appName}.app bundle...`);
    runTauriBuild(["--bundles", "app"]);
  }

  if (!fs.existsSync(appBundle)) {
    console.error(`App bundle not found at: ${appBundle}`);
    process.exit(1);
  }

  let installedAppPath = appBundle;
  if (createAppMenu) {
    let appsDir = "/Applications";
    try {
      fs.accessSync(appsDir, fs.constants.W_OK);
    } catch {
      appsDir = path.join(os.homedir(), "Applications");
      fs.mkdirSync(appsDir, { recursive: true });
    }
    const destApp = path.join(appsDir, `${appName}.app`);
    fs.rmSync(destApp, { recursive: true, force: true });
    execFileSync("ditto", [appBundle, destApp], { stdio: "inherit" });
    installedAppPath = destApp;
    console.log(`Installed app: ${destApp}`);
  }

  if (createDesktop) {
    const desktopDir = path.join(os.homedir(), "Desktop");
    const aliasPath = path.join(desktopDir, appName);
    const aliasAppPath = path.join(desktopDir, `${appName}.app`);
    fs.rmSync(aliasPath, { recursive: true, force: true });
    fs.rmSync(aliasAppPath, { recursive: true, force: true });

    try {
      const esc = (s) => s.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
      const script = [
        'tell application "Finder"',
        `  make new alias file at (POSIX file "${esc(desktopDir)}") to (POSIX file "${esc(installedAppPath)}") with properties {name:"${esc(appName)}"}`,
        "end tell",
      ].join("\n");
      execFileSync("osascript", ["-e", script], { stdio: "inherit" });
      console.log(`Desktop shortcut: ${aliasPath}`);
    } catch {
      fs.symlinkSync(installedAppPath, aliasPath);
      console.log(`Desktop symlink: ${aliasPath}`);
    }
  }
} else {
  console.error("Shortcuts are only supported on Windows and macOS.");
  process.exit(1);
}
