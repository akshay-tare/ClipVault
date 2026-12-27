/**
 * @file Application entry point for ClipVault's React frontend.
 * Mounts the root `App` component inside `StrictMode` and loads global styles.
 */
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from '@/app/App';
import '@/shared/styles/index.css';

// Mount the app into the `#root` element declared in index.html.
// StrictMode enables extra development-time checks without affecting production builds.
createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
