/**
 * @file Redux Toolkit slice managing main-window navigation, search/filter controls,
 * item selection, and transient toast notifications.
 */
import { createSlice, type PayloadAction } from '@reduxjs/toolkit';
import type { FormatKind, SearchMode, SortBy } from '@/entities/types';

/** Top-level sidebar navigation destinations inside the main window. */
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

/** Sub-tabs available inside the Settings view. */
export type SettingsTab =
  | 'general'
  | 'appearance'
  | 'clipboard'
  | 'shortcuts'
  | 'privacy'
  | 'storage'
  | 'backup'
  | 'about';

/** Transient status banner displayed in the bottom-right corner of the main window. */
export interface ToastMessage {
  id: number;
  kind: 'info' | 'success' | 'error';
  text: string;
}

/** Shape of the `ui` Redux state branch. */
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
    /** Switches the active sidebar section, clears selection, and syncs type filters when choosing a `type:*` view. */
    setActiveNav(state, action: PayloadAction<NavSection>) {
      state.activeNav = action.payload;
      state.selectedItemId = null;
      // Derive formatFilter automatically for sidebar type shortcuts so the list and filter chips stay aligned.
      if (action.payload.startsWith('type:')) {
        state.formatFilter = action.payload.replace('type:', '') as FormatKind;
      } else {
        state.formatFilter = null;
      }
    },
    /** Selects which tab is displayed inside Settings. */
    setSettingsTab(state, action: PayloadAction<SettingsTab>) {
      state.settingsTab = action.payload;
    },
    /** Sets or clears the currently inspected clipboard item ID. */
    setSelectedItemId(state, action: PayloadAction<string | null>) {
      state.selectedItemId = action.payload;
    },
    /** Updates the live search box query text. */
    setSearchQuery(state, action: PayloadAction<string>) {
      state.searchQuery = action.payload;
    },
    /** Toggles between literal substring and regular-expression search modes. */
    setSearchMode(state, action: PayloadAction<SearchMode>) {
      state.searchMode = action.payload;
    },
    /** Enables or disables case-sensitive matching for search queries. */
    setCaseSensitive(state, action: PayloadAction<boolean>) {
      state.caseSensitive = action.payload;
    },
    /** Applies or clears the format type filter chip. */
    setFormatFilter(state, action: PayloadAction<FormatKind | null>) {
      state.formatFilter = action.payload;
    },
    /** Changes the sort order of the history list. */
    setSortBy(state, action: PayloadAction<SortBy>) {
      state.sortBy = action.payload;
    },
    /** Resets search query, search mode, case sensitivity, format filter, and sort order back to defaults. */
    resetFilters(state) {
      state.searchQuery = '';
      state.searchMode = 'literal';
      state.caseSensitive = false;
      state.formatFilter = null;
      state.sortBy = 'newest';
    },
    /** Displays a new toast notification stamped with the current timestamp as its unique ID. */
    showToast(state, action: PayloadAction<Omit<ToastMessage, 'id'>>) {
      state.toast = { ...action.payload, id: Date.now() };
    },
    /** Dismisses the currently visible toast notification. */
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
