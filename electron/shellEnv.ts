import { execFile } from 'child_process';
import crypto from 'crypto';
import path from 'path';

const SHELL_ENV_TIMEOUT_MS = 5000;
const COMMON_UNIX_BIN_DIRS = [
  '/opt/homebrew/bin',
  '/opt/homebrew/sbin',
  '/usr/local/bin',
  '/opt/local/bin',
  '/usr/bin',
  '/bin',
  '/usr/sbin',
  '/sbin'
];

/**
 * Apps started from Finder, the Dock or a desktop launcher get a minimal
 * environment, not the one from the user's shell profile. Services launched
 * from here then fail with "mvn: command not found", no JAVA_HOME, no nvm node.
 *
 * Read the environment of an interactive login shell (the same approach
 * VS Code uses) and merge it into process.env, so every spawned service sees
 * what it would see in Terminal. No-op on Windows.
 */
export async function loadLoginShellEnv(): Promise<void> {
  if (process.platform === 'win32') return;
  // Started from a terminal (incl. npm run dev): the inherited environment is
  // already the user's, possibly with deliberate overrides (nvm use, an
  // exported JAVA_HOME) that the profile defaults must not replace.
  if (process.env.SHLVL || process.env.TERM) {
    ensureCommonBinDirs();
    return;
  }

  const shell =
    process.env.SHELL || (process.platform === 'darwin' ? '/bin/zsh' : '/bin/sh');
  const mark = `__MSC_ENV_${crypto.randomBytes(6).toString('hex')}__`;
  const execPath = `'${process.execPath.replace(/'/g, `'\\''`)}'`;
  const script = `${execPath} -e 'process.stdout.write("${mark}" + JSON.stringify(process.env) + "${mark}")'`;

  const shellEnv = await new Promise<Record<string, string> | null>((resolve) => {
    execFile(
      shell,
      ['-ilc', script],
      {
        timeout: SHELL_ENV_TIMEOUT_MS,
        maxBuffer: 4 * 1024 * 1024,
        env: { ...process.env, ELECTRON_RUN_AS_NODE: '1', ELECTRON_NO_ATTACH_CONSOLE: '1' }
      },
      (_err, stdout) => {
        const text = String(stdout ?? '');
        const start = text.indexOf(mark);
        const end = text.lastIndexOf(mark);
        if (start === -1 || end <= start) {
          resolve(null);
          return;
        }
        try {
          resolve(JSON.parse(text.slice(start + mark.length, end)));
        } catch {
          resolve(null);
        }
      }
    );
  });

  if (shellEnv) {
    // Per-process shell state, not configuration.
    for (const key of [
      'ELECTRON_RUN_AS_NODE',
      'ELECTRON_NO_ATTACH_CONSOLE',
      'PWD',
      'OLDPWD',
      'SHLVL',
      '_'
    ]) {
      delete shellEnv[key];
    }
    for (const [key, value] of Object.entries(shellEnv)) {
      if (typeof value === 'string') process.env[key] = value;
    }
  }

  ensureCommonBinDirs();
}

/** Appends the usual install locations to PATH if they are missing. */
function ensureCommonBinDirs(): void {
  const parts = new Set((process.env.PATH ?? '').split(path.delimiter).filter(Boolean));
  for (const dir of COMMON_UNIX_BIN_DIRS) parts.add(dir);
  process.env.PATH = [...parts].join(path.delimiter);
}
