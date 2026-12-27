/**
 * @file Top-level application shell that wires the Redux store and renders either the
 * compact Quick Paste popup or the full main desktop window based on Tauri window label.
 */
import { Provider } from 'react-redux';
import { store } from '@/app/store/store';
import { MainWindow } from '@/app/windows/MainWindow';
import { QuickPasteView } from '@/features/quick-paste/QuickPasteView';
import { getWindowLabel } from '@/shared/ipc/client';

/**
 * Root React component for both the `main` and `quick-paste` webview windows.
 */
export function App() {
  // Determine which window surface this webview represents (`?window=quick-paste` in browser preview).
  const windowLabel = getWindowLabel();
  return (
    <Provider store={store}>
      {windowLabel === 'quick-paste' ? <QuickPasteView /> : <MainWindow />}
    </Provider>
  );
}
