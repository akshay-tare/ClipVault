import { Provider } from 'react-redux';
import { store } from '@/app/store/store';
import { MainWindow } from '@/app/windows/MainWindow';
import { QuickPasteView } from '@/features/quick-paste/QuickPasteView';
import { getWindowLabel } from '@/shared/ipc/client';

export function App() {
  const windowLabel = getWindowLabel();
  return (
    <Provider store={store}>
      {windowLabel === 'quick-paste' ? <QuickPasteView /> : <MainWindow />}
    </Provider>
  );
}
