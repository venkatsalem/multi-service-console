import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';
import { packager } from '@electron/packager';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const rootDir = path.resolve(__dirname, '..');
const assetsDir = path.join(rootDir, 'assets');

// Usage: node scripts/package.mjs [--platform=win32|darwin|linux] [--arch=x64|arm64|universal]
// Defaults to the machine you are building on.
function readArg(name, fallback) {
  const prefix = `--${name}=`;
  const hit = process.argv.slice(2).find((a) => a.startsWith(prefix));
  return hit ? hit.slice(prefix.length) : fallback;
}

const platform = readArg('platform', process.platform);
const arch = readArg('arch', process.arch);

if (!['win32', 'darwin', 'linux'].includes(platform)) {
  console.error(`Unsupported platform: ${platform}`);
  process.exit(1);
}

if (platform === 'darwin' && process.platform !== 'darwin') {
  console.warn(
    'Warning: macOS apps should be packaged on a Mac. Cross-packaging from ' +
      'another OS cannot sign the app and may break framework symlinks.'
  );
}

/**
 * Builds assets/icon.icns from assets/icon.png if it is missing.
 * An .icns file may embed PNG data directly; the entry type depends on size.
 */
function ensureIcns() {
  const icnsPath = path.join(assetsDir, 'icon.icns');
  if (fs.existsSync(icnsPath)) return icnsPath;
  const png = fs.readFileSync(path.join(assetsDir, 'icon.png'));
  const width = png.readUInt32BE(16);
  const types = { 16: 'icp4', 32: 'icp5', 64: 'icp6', 128: 'ic07', 256: 'ic08', 512: 'ic09', 1024: 'ic10' };
  const type = types[width];
  if (!type) {
    console.warn(`icon.png is ${width}px; no matching .icns size, using Electron's default icon.`);
    return undefined;
  }
  const entryHeader = Buffer.alloc(8);
  entryHeader.write(type, 0, 'ascii');
  entryHeader.writeUInt32BE(8 + png.length, 4);
  const fileHeader = Buffer.alloc(8);
  fileHeader.write('icns', 0, 'ascii');
  fileHeader.writeUInt32BE(8 + 8 + png.length, 4);
  fs.writeFileSync(icnsPath, Buffer.concat([fileHeader, entryHeader, png]));
  console.log('Generated', icnsPath);
  return icnsPath;
}

function iconFor(target) {
  if (target === 'win32') return path.join(assetsDir, 'icon.ico');
  if (target === 'darwin') return ensureIcns();
  return path.join(assetsDir, 'icon.png');
}

/**
 * Optional macOS signing/notarization, enabled only when the environment
 * provides credentials:
 *   MACOS_SIGN_IDENTITY         e.g. "Developer ID Application: Name (TEAMID)"
 *   APPLE_ID, APPLE_APP_SPECIFIC_PASSWORD, APPLE_TEAM_ID   (for notarization)
 */
function macSigningOptions() {
  const opts = {};
  if (process.env.MACOS_SIGN_IDENTITY) {
    opts.osxSign = { identity: process.env.MACOS_SIGN_IDENTITY };
    if (
      process.env.APPLE_ID &&
      process.env.APPLE_APP_SPECIFIC_PASSWORD &&
      process.env.APPLE_TEAM_ID
    ) {
      opts.osxNotarize = {
        appleId: process.env.APPLE_ID,
        appleIdPassword: process.env.APPLE_APP_SPECIFIC_PASSWORD,
        teamId: process.env.APPLE_TEAM_ID
      };
    }
  }
  return opts;
}

async function main() {
  const appPaths = await packager({
    dir: rootDir,
    name: 'Multi-Service Console',
    platform,
    arch,
    out: path.join(rootDir, 'release'),
    overwrite: true,
    prune: false,
    icon: iconFor(platform),
    appBundleId: 'com.venkat.multiserviceconsole',
    appCategoryType: 'public.app-category.developer-tools',
    ...(platform === 'darwin' ? macSigningOptions() : {}),
    win32metadata: {
      CompanyName: 'Venkat Apps',
      FileDescription: 'Multi-Service Console',
      ProductName: 'Multi-Service Console',
      InternalName: 'Multi-Service Console',
      OriginalFilename: 'Multi-Service Console.exe'
    },
    ignore: [
      /^\/src($|\/)/,
      /^\/electron($|\/)/,
      /^\/shared($|\/)/,
      /^\/scripts($|\/)/,
      /^\/\.git($|\/)/,
      /^\/node_modules($|\/)/,
      /^\/release($|\/)/,
      /^\/tsconfig.*\.json$/,
      /^\/vite\.config\.ts$/,
      /^\/index\.html$/,
      /^\/README\.md$/,
      /^\/\.gitignore$/
    ]
  });

  console.log('Packaged app to:', appPaths.join(', '));
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
