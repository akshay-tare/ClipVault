/**
 * @file Central Redux Toolkit store configuration for shared UI navigation, filter, and toast state.
 */
import { configureStore } from '@reduxjs/toolkit';
import uiReducer from './uiSlice';

/** Global Redux store instance consumed by the React `Provider` in `App.tsx`. */
export const store = configureStore({
  reducer: {
    ui: uiReducer,
  },
});

/** Inferred root state shape for selectors. */
export type RootState = ReturnType<typeof store.getState>;
/** Inferred dispatch function type for actions. */
export type AppDispatch = typeof store.dispatch;
