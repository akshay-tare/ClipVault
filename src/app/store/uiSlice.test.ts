/**
 * @file Unit tests for the `uiSlice` Redux Toolkit reducer and action creators.
 */
import { afterEach, describe, expect, it, vi } from 'vitest';
import uiReducer, {
  clearToast,
  resetFilters,
  setActiveNav,
  setCaseSensitive,
  setFormatFilter,
  setSearchMode,
  setSearchQuery,
  setSelectedItemId,
  setSettingsTab,
  setSortBy,
  showToast,
} from './uiSlice';

describe('uiSlice', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('returns the default initial state', () => {
    expect(uiReducer(undefined, { type: 'unknown' })).toEqual({
      activeNav: 'history',
      settingsTab: 'privacy',
      selectedItemId: null,
      searchQuery: '',
      searchMode: 'literal',
      caseSensitive: false,
      formatFilter: null,
      sortBy: 'newest',
      toast: null,
    });
  });

  it('updates activeNav, clears selectedItemId, and syncs formatFilter for type:* sections', () => {
    let state = uiReducer(undefined, setSelectedItemId('item-42'));
    state = uiReducer(state, setActiveNav('type:code'));

    expect(state.activeNav).toBe('type:code');
    expect(state.selectedItemId).toBeNull();
    expect(state.formatFilter).toBe('code');
  });

  it('clears formatFilter when navigating from a type:* section to a non-type section', () => {
    let state = uiReducer(undefined, setActiveNav('type:image'));
    expect(state.formatFilter).toBe('image');

    state = uiReducer(state, setActiveNav('favorites'));
    expect(state.activeNav).toBe('favorites');
    expect(state.formatFilter).toBeNull();
  });

  it('updates settingsTab and selectedItemId', () => {
    let state = uiReducer(undefined, setSettingsTab('shortcuts'));
    expect(state.settingsTab).toBe('shortcuts');

    state = uiReducer(state, setSelectedItemId('item-7'));
    expect(state.selectedItemId).toBe('item-7');

    state = uiReducer(state, setSelectedItemId(null));
    expect(state.selectedItemId).toBeNull();
  });

  it('updates searchQuery, searchMode, caseSensitive, formatFilter, and sortBy', () => {
    let state = uiReducer(undefined, setSearchQuery('cargo test'));
    state = uiReducer(state, setSearchMode('regex'));
    state = uiReducer(state, setCaseSensitive(true));
    state = uiReducer(state, setFormatFilter('url'));
    state = uiReducer(state, setSortBy('most_used'));

    expect(state.searchQuery).toBe('cargo test');
    expect(state.searchMode).toBe('regex');
    expect(state.caseSensitive).toBe(true);
    expect(state.formatFilter).toBe('url');
    expect(state.sortBy).toBe('most_used');
  });

  it('resets filter fields while preserving navigation, selection, settingsTab, and toast', () => {
    vi.spyOn(Date, 'now').mockReturnValue(1_700_000_000_000);

    let state = uiReducer(undefined, setActiveNav('pinned'));
    state = uiReducer(state, setSettingsTab('storage'));
    state = uiReducer(state, setSelectedItemId('item-9'));
    state = uiReducer(state, setSearchQuery('token'));
    state = uiReducer(state, setSearchMode('regex'));
    state = uiReducer(state, setCaseSensitive(true));
    state = uiReducer(state, setFormatFilter('email'));
    state = uiReducer(state, setSortBy('oldest'));
    state = uiReducer(state, showToast({ kind: 'info', text: 'Saved' }));

    state = uiReducer(state, resetFilters());

    expect(state).toEqual({
      activeNav: 'pinned',
      settingsTab: 'storage',
      selectedItemId: 'item-9',
      searchQuery: '',
      searchMode: 'literal',
      caseSensitive: false,
      formatFilter: null,
      sortBy: 'newest',
      toast: { id: 1_700_000_000_000, kind: 'info', text: 'Saved' },
    });
  });

  it('shows a toast stamped with Date.now() and clears it', () => {
    vi.spyOn(Date, 'now').mockReturnValue(1_712_345_678_901);

    let state = uiReducer(undefined, showToast({ kind: 'success', text: 'Copied to clipboard' }));
    expect(state.toast).toEqual({
      id: 1_712_345_678_901,
      kind: 'success',
      text: 'Copied to clipboard',
    });

    state = uiReducer(state, clearToast());
    expect(state.toast).toBeNull();
  });
});
