/**
 * @file Pre-typed Redux hooks bound to ClipVault's `RootState` and `AppDispatch`.
 */
import { useDispatch, useSelector } from 'react-redux';
import type { AppDispatch, RootState } from './store';

/** Typed wrapper around `useDispatch` for dispatching ClipVault store actions. */
export const useAppDispatch = useDispatch.withTypes<AppDispatch>();
/** Typed wrapper around `useSelector` for reading ClipVault store state. */
export const useAppSelector = useSelector.withTypes<RootState>();
