import type { MultiServiceConsoleApi } from '../shared/api';

declare global {
  interface Window {
    serviceConsole: MultiServiceConsoleApi;
  }
}

export {};
