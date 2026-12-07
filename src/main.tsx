import React from 'react';
import ReactDOM from 'react-dom/client';
import '@fontsource/google-sans/latin-400.css';
import '@fontsource/google-sans/latin-500.css';
import '@fontsource/google-sans/latin-600.css';
import '@fontsource/jetbrains-mono/latin-400.css';
import '@fontsource/jetbrains-mono/latin-500.css';
import '@fontsource/jetbrains-mono/latin-600.css';
import { App } from './App';
import { createTauriConsoleApi } from './lib/tauriConsoleApi';
import './styles.css';

async function bootstrap(): Promise<void> {
  window.serviceConsole = await createTauriConsoleApi();
  ReactDOM.createRoot(document.getElementById('root')!).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>
  );
}

void bootstrap();
