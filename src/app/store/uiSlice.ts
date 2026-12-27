import { createSlice, type PayloadAction } from '@reduxjs/toolkit';
import type { FormatKind, SearchMode, SortBy } from '@/entities/types';

export type NavSection =
  | 'history'
  | 'pinned'
  | 'favorites'
  | 'snippets'
  | 'rules'
  | 'stats'
  | 'type:text'
  | 'type:code'
  | 'type:url'
  | 'type:image'
  | 'type:file_ref'
  | 'trash'
  | 'settings';

export type SettingsTab =
  | 'general'
  | 'appearance'
  | 'clipboard'
  | 'shortcuts'
  | 'privacy'
  | 'storage'
  | 'backup'
  | 'about';

export interface ToastMessage {
  id: number;
  kind: 'info' | 'success' | 'error';
  text: string;
}

interface UiState {
  activeNav: NavSection;
  settingsTab: SettingsTab;
  selectedItemId: string | null;
  searchQuery: string;
  searchMode: SearchMode;
  caseSensitive: boolean;
  formatFilter: FormatKind | null;
  sortBy: SortBy;
  toast: ToastMessage | null;
}

const initialState: UiState = {
  activeNav: 'history',
  settingsTab: 'privacy',
  selectedItemId: null,
  searchQuery: '',
  searchMode: 'literal',
  caseSensitive: false,
  formatFilter: null,
  sortBy: 'newest',
  toast: null,
};

const uiSlice = createSlice({
  name: 'ui',
  initialState,
  reducers: {
    setActiveNav(state, action: PayloadAction<NavSection>) {
      state.activeNav = action.payload;
      state.selectedItemId = null;
      if (action.payload.startsWith('type:')) {
        state.formatFilter = action.payload.replace('type:', '') as FormatKind;
      } else {
        state.formatFilter = null;
      }
    },
    setSettingsTab(state, action: PayloadAction<SettingsTab>) {
      state.settingsTab = action.payload;
    },
    setSelectedItemId(state, action: PayloadAction<string | null>) {
      state.selectedItemId = action.payload;
    },
    setSearchQuery(state, action: PayloadAction<string>) {
      state.searchQuery = action.payload;
    },
    setSearchMode(state, action: PayloadAction<SearchMode>) {
      state.searchMode = action.payload;
    },
    setCaseSensitive(state, action: PayloadAction<boolean>) {
      state.caseSensitive = action.payload;
    },
    setFormatFilter(state, action: PayloadAction<FormatKind | null>) {
      state.formatFilter = action.payload;
    },
    setSortBy(state, action: PayloadAction<SortBy>) {
      state.sortBy = action.payload;
    },
    resetFilters(state) {
      state.searchQuery = '';
      state.searchMode = 'literal';
      state.caseSensitive = false;
      state.formatFilter = null;
      state.sortBy = 'newest';
    },
    showToast(state, action: PayloadAction<Omit<ToastMessage, 'id'>>) {
      state.toast = { ...action.payload, id: Date.now() };
    },
    clearToast(state) {
      state.toast = null;
    },
  },
});

export const {
  setActiveNav,
  setSettingsTab,
  setSelectedItemId,
  setSearchQuery,
  setSearchMode,
  setCaseSensitive,
  setFormatFilter,
  setSortBy,
  resetFilters,
  showToast,
  clearToast,
} = uiSlice.actions;

export default uiSlice.reducer;
