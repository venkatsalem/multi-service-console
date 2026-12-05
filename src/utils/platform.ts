// Platform-aware labels and comparisons for the renderer.
const platform: string = window.serviceConsole?.platform ?? 'win32';

export const isMac = platform === 'darwin';
export const isWindows = platform === 'win32';

/** "Ctrl+F" on Windows/Linux, "⌘F" on macOS. */
export function shortcutLabel(key: string): string {
  return isMac ? `⌘${key}` : `Ctrl+${key}`;
}

export const fileManagerName = isMac ? 'Finder' : isWindows ? 'Explorer' : 'File Manager';

export const revealInFileManagerLabel = isMac
  ? 'Reveal in Finder'
  : `Show in ${fileManagerName}`;

export const workingDirPlaceholder = isWindows
  ? 'D:\\Projects\\order-service'
  : '~/Projects/order-service';

/**
 * Compares paths the way the OS does by default: case-insensitive on Windows
 * and macOS (APFS/HFS+ default), case-sensitive elsewhere.
 */
export function pathsEqual(a: string, b: string): boolean {
  return isWindows || isMac ? a.toLowerCase() === b.toLowerCase() : a === b;
}
