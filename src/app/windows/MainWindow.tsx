/**
 * @file Primary desktop workspace shell for ClipVault.
 * Coordinates sidebar navigation, collections, vault lock gating, onboarding consent,
 * live IPC event subscriptions, debounced history loading, and the responsive Inspector drawer.
 */
import { useCallback, useEffect, useState } from 'react';
import {
  Clock,
  Pin,
  Star,
  AlignLeft,
  Code2,
  Link2,
  Image as ImageIcon,
  File,
  Trash2,
  Settings,
  ShieldCheck,
  PauseCircle,
  EyeOff,
  Folder,
  Lock,
  Plus,
  X,
  BarChart3,
  Wand2,
  BookmarkPlus,
} from 'lucide-react';
import { useAppDispatch, useAppSelector } from '@/app/store/hooks';
import {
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
  type NavSection,
} from '@/app/store/uiSlice';
import type {
  AppSettings,
  ClipboardItemDetail,
  ClipboardItemSummary,
  CollectionItem,
  MonitoringStatus,
  VaultStatus,
} from '@/entities/types';
import { ipc } from '@/shared/ipc/client';
import { cn } from '@/shared/lib/cn';
import { OnboardingPage } from '@/features/onboarding/OnboardingPage';
import { HistoryView } from '@/features/history/HistoryView';
import { ItemInspector } from '@/features/item-inspector/ItemInspector';
import { SettingsView } from '@/features/settings/SettingsView';
import { SnippetsView } from '@/features/snippets/SnippetsView';
import { StatsView } from '@/features/stats/StatsView';
import { RulesView } from '@/features/rules/RulesView';
import { formatKindLabel } from '@/entities/format';

const NAV_PRIMARY: Array<{ id: NavSection; label: string; icon: typeof Clock }> = [
  { id: 'history', label: 'History', icon: Clock },
  { id: 'pinned', label: 'Pinned', icon: Pin },
  { id: 'favorites', label: 'Favorites', icon: Star },
  { id: 'snippets', label: 'Snippets', icon: Code2 },
  { id: 'rules', label: 'Rules', icon: Wand2 },
  { id: 'stats', label: 'Stats', icon: BarChart3 },
];

const NAV_TYPES: Array<{ id: NavSection; label: string; icon: typeof AlignLeft }> = [
  { id: 'type:text', label: 'Text', icon: AlignLeft },
  { id: 'type:code', label: 'Code', icon: Code2 },
  { id: 'type:url', label: 'Links', icon: Link2 },
  { id: 'type:image', label: 'Images', icon: ImageIcon },
  { id: 'type:file_ref', label: 'Files', icon: File },
];

/**
 * Renders the full ClipVault main window: sidebar, active feature view, optional inspector
 * pane/drawer, status bar, vault-lock overlay, onboarding gate, and toast banner.
 */
export function MainWindow() {
  const dispatch = useAppDispatch();
  const ui = useAppSelector((s) => s.ui);

  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [status, setStatus] = useState<MonitoringStatus | null>(null);
  const [items, setItems] = useState<ClipboardItemSummary[]>([]);
  const [totalCount, setTotalCount] = useState(0);
  const [loadingList, setLoadingList] = useState(true);
  const [detail, setDetail] = useState<ClipboardItemDetail | null>(null);
  const [loadingDetail, setLoadingDetail] = useState(false);
  const [regexError, setRegexError] = useState<string | null>(null);
  const [dateRange, setDateRange] = useState<'all' | 'today' | '7d'>('all');
  const [sourceAppFilter, setSourceAppFilter] = useState('');
  const [savedFilters, setSavedFilters] = useState<
    Array<{
      id: string;
      name: string;
      dateRange: 'all' | 'today' | '7d';
      sourceApp: string;
      formatFilter: typeof ui.formatFilter;
      searchQuery: string;
      searchMode: typeof ui.searchMode;
    }>
  >(() => {
    try {
      const raw = window.localStorage.getItem('clipvault.savedFilters.v1');
      return raw ? (JSON.parse(raw) as Array<{
        id: string;
        name: string;
        dateRange: 'all' | 'today' | '7d';
        sourceApp: string;
        formatFilter: typeof ui.formatFilter;
        searchQuery: string;
        searchMode: typeof ui.searchMode;
      }>) : [];
    } catch {
      return [];
    }
  });
  const [bulkIds, setBulkIds] = useState<string[]>([]);
  const [counts, setCounts] = useState({ pinned: 0, favorites: 0, trash: 0 });
  const [collections, setCollections] = useState<CollectionItem[]>([]);
  const [activeCollectionId, setActiveCollectionId] = useState<string | null>(null);
  const [newCollectionName, setNewCollectionName] = useState('');
  const [onboardingDismissed, setOnboardingDismissed] = useState(false);
  const [vaultStatus, setVaultStatus] = useState<VaultStatus | null>(null);
  const [unlockPassphrase, setUnlockPassphrase] = useState('');

  const isTrash = ui.activeNav === 'trash';
  const isSettings = ui.activeNav === 'settings';
  const isSnippets = ui.activeNav === 'snippets';
  const isRules = ui.activeNav === 'rules';
  const isStats = ui.activeNav === 'stats';

  // Apply resolved theme (`dark`/`light`) and reduced-motion class to `<html>`.
  useEffect(() => {
    if (!settings) return;
    const root = document.documentElement;
    const resolvedTheme =
      settings.theme === 'system'
        ? window.matchMedia('(prefers-color-scheme: dark)').matches
          ? 'dark'
          : 'light'
        : settings.theme;
    root.setAttribute('data-theme', resolvedTheme);
    root.classList.toggle('reduced-motion', settings.reducedMotion);
  }, [settings]);

  // Auto-dismiss transient toast notifications after 3 seconds.
  useEffect(() => {
    if (!ui.toast) return;
    const t = window.setTimeout(() => dispatch(clearToast()), 3000);
    return () => window.clearTimeout(t);
  }, [ui.toast, dispatch]);

  const toast = useCallback(
    (kind: 'info' | 'success' | 'error', text: string) => {
      dispatch(showToast({ kind, text }));
    },
    [dispatch],
  );

  const refreshMeta = useCallback(async () => {
    const [s, m, u, cols, vs] = await Promise.all([
      ipc.getSettings(),
      ipc.getMonitoringStatus(),
      ipc.getStorageUsage(),
      ipc.listCollections(),
      ipc.getVaultStatus(),
    ]);
    setSettings(s);
    setStatus(m);
    setCounts({ pinned: u.pinnedItems, favorites: u.favoriteItems, trash: u.trashedItems });
    setCollections(cols);
    setVaultStatus(vs);
  }, []);

  const loadList = useCallback(async () => {
    if (isSettings || isStats || isRules) return;
    setLoadingList(true);
    try {
      const sinceMs =
        dateRange === 'today'
          ? new Date(new Date().getFullYear(), new Date().getMonth(), new Date().getDate()).getTime()
          : dateRange === '7d'
            ? Date.now() - 7 * 86_400_000
            : undefined;
      const filters = {
        pinnedOnly: ui.activeNav === 'pinned' ? true : undefined,
        favoritesOnly: ui.activeNav === 'favorites' ? true : undefined,
        formatKinds: ui.formatFilter ? [ui.formatFilter] : undefined,
        collectionId: activeCollectionId ?? undefined,
        sourceApp: sourceAppFilter || undefined,
        sinceMs,
        sortBy: ui.sortBy,
        limit: 150,
      };
      if (isTrash) {
        const page = await ipc.listTrash({ sortBy: 'newest', limit: 150 });
        setItems(page.items);
        setTotalCount(page.totalCount);
        setRegexError(null);
      } else if (ui.searchQuery.trim()) {
        if (ui.searchMode === 'regex') {
          const check = await ipc.validateRegex(ui.searchQuery, ui.caseSensitive);
          if (!check.valid) {
            setRegexError(check.error ?? 'Invalid regular expression');
            setLoadingList(false);
            return;
          }
          setRegexError(null);
        } else {
          setRegexError(null);
        }
        const res = await ipc.searchItems({
          query: ui.searchQuery,
          mode: ui.searchMode,
          caseSensitive: ui.caseSensitive,
          filters,
        });
        setItems(res.page.items);
        setTotalCount(res.page.totalCount);
      } else {
        setRegexError(null);
        const page = await ipc.listHistory(filters);
        setItems(page.items);
        setTotalCount(page.totalCount);
      }
    } catch (e) {
      toast('error', e instanceof Error ? e.message : 'Failed to load items.');
    } finally {
      setLoadingList(false);
    }
  }, [
    isSettings,
    isStats,
    isRules,
    isTrash,
    ui.activeNav,
    ui.formatFilter,
    ui.sortBy,
    ui.searchQuery,
    ui.searchMode,
    ui.caseSensitive,
    activeCollectionId,
    dateRange,
    sourceAppFilter,
    toast,
  ]);

  useEffect(() => {
    void refreshMeta();
  }, [refreshMeta]);

  // Debounce list reloads by 60 ms so rapid typing or filter toggles coalesce into one IPC call.
  useEffect(() => {
    const timer = window.setTimeout(() => {
      void loadList();
    }, 60);
    return () => window.clearTimeout(timer);
  }, [loadList]);

  // Subscribe to native Tauri revision events so changes from Quick Paste or clipboard capture stay in sync.
  useEffect(() => {
    const unsubs = [
      ipc.subscribe('history:changed', () => {
        void loadList();
        void refreshMeta();
      }),
      ipc.subscribe('monitoring:changed', () => {
        void ipc.getMonitoringStatus().then(setStatus);
        void ipc.getVaultStatus().then(setVaultStatus);
      }),
      ipc.subscribe('settings:changed', () => {
        void ipc.getSettings().then(setSettings);
      }),
    ];
    return () => {
      unsubs.forEach((p) => void p.then((fn) => fn()));
    };
  }, [loadList, refreshMeta]);

  // Load full content for the selected item; `cancelled` guards against stale out-of-order responses.
  useEffect(() => {
    if (!ui.selectedItemId || isSettings) {
      setDetail(null);
      return;
    }
    let cancelled = false;
    setLoadingDetail(true);
    void ipc
      .getItem(ui.selectedItemId)
      .then((d) => {
        if (!cancelled) setDetail(d);
      })
      .catch(() => {
        if (!cancelled) setDetail(null);
      })
      .finally(() => {
        if (!cancelled) setLoadingDetail(false);
      });
    return () => {
      cancelled = true;
    };
  }, [ui.selectedItemId, isSettings]);

  const handleUpdateSettings = async (next: AppSettings) => {
    try {
      const saved = await ipc.updateSettings(next);
      setSettings(saved);
    } catch (e) {
      toast('error', e instanceof Error ? e.message : 'Could not save settings.');
    }
  };

  if (!settings || !status) {
    return (
      <div className="flex h-full items-center justify-center bg-[var(--canvas)] text-[13px] text-[var(--muted)]">
        Starting ClipVault…
      </div>
    );
  }

  // Gate the entire workspace behind the lock screen whenever the encrypted vault is locked.
  if (vaultStatus?.state === 'locked') {
    return (
      <div className="flex h-full w-full items-center justify-center bg-[var(--canvas)] p-6">
        <div className="w-full max-w-sm rounded-[14px] border border-[var(--border)] bg-[var(--surface)] p-6 text-center shadow-[var(--shadow)]">
          <div className="mx-auto mb-3 flex h-12 w-12 items-center justify-center rounded-[12px] bg-[var(--primary-soft)] text-[var(--primary)]">
            <Lock className="h-6 w-6" />
          </div>
          <h1 className="text-[19px] font-semibold text-[var(--text)]">ClipVault is locked</h1>
          <p className="mt-1 text-[12.5px] text-[var(--muted)]">
            Clipboard capture is paused and all previews are hidden while locked.
          </p>
          {vaultStatus.mode === 'passphrase' && (
            <input
              type="password"
              value={unlockPassphrase}
              onChange={(e) => setUnlockPassphrase(e.target.value)}
              placeholder="Enter vault passphrase"
              className="cv-focus mt-4 w-full rounded-[8px] border border-[var(--border)] bg-[var(--canvas)] px-3 py-2 text-[13px] text-[var(--text)]"
            />
          )}
          <button
            type="button"
            onClick={() => {
              const pw = unlockPassphrase;
              setUnlockPassphrase('');
              void ipc
                .unlockVault(vaultStatus.mode === 'passphrase' ? pw : undefined)
                .then((next) => {
                  setVaultStatus(next);
                  void loadList();
                  void refreshMeta();
                })
                .catch((e) => {
                  toast('error', e instanceof Error ? e.message : 'Unlock failed.');
                });
            }}
            className="cv-focus mt-4 w-full rounded-[8px] bg-[var(--primary)] py-2 text-[13px] font-medium text-white hover:bg-[var(--primary-hover)]"
          >
            Unlock vault
          </button>
        </div>
      </div>
    );
  }

  // Show first-run privacy consent screen before capturing clipboard data.
  if (!settings.consentGranted && !onboardingDismissed) {
    return (
      <OnboardingPage
        onEnable={() => {
          void handleUpdateSettings({ ...settings, consentGranted: true }).then(() => {
            void ipc.setPaused(false);
            toast('success', 'Clipboard monitoring enabled locally.');
          });
        }}
        onNotNow={() => setOnboardingDismissed(true)}
      />
    );
  }

  const availableSources = Array.from(
    new Set(items.map((i) => i.sourceApp).filter((s): s is string => Boolean(s))),
  ).sort();

  const toggleBulkId = (id: string) => {
    setBulkIds((prev) => (prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id]));
  };

  const pageTitle = (() => {
    if (activeCollectionId) {
      return collections.find((c) => c.id === activeCollectionId)?.name ?? 'Collection';
    }
    if (ui.activeNav === 'history') return 'History';
    if (ui.activeNav === 'pinned') return 'Pinned';
    if (ui.activeNav === 'favorites') return 'Favorites';
    if (ui.activeNav === 'trash') return 'Trash';
    if (ui.activeNav.startsWith('type:')) {
      return formatKindLabel(ui.activeNav.replace('type:', '') as typeof ui.formatFilter & string);
    }
    return 'History';
  })();

  return (
    <div className="flex h-full w-full flex-col overflow-hidden bg-[var(--canvas)] text-[var(--text)]">
      {/* Main workspace */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        {/* Sidebar */}
        <aside className="flex w-[224px] shrink-0 flex-col border-r border-[var(--border)] bg-[var(--surface)]">
          <div className="flex items-center gap-2.5 border-b border-[var(--border)] px-4 py-3.5">
            <img src="/brand/clipvault-icon.svg" alt="ClipVault" className="h-6 w-6" />
            <span className="text-[15px] font-bold tracking-tight text-[var(--text)]">
              ClipVault
            </span>
          </div>

          <nav className="flex-1 overflow-y-auto px-2.5 py-3">
            <div className="space-y-0.5">
              {NAV_PRIMARY.map((item) => {
                const Icon = item.icon;
                const active = ui.activeNav === item.id;
                const count =
                  item.id === 'pinned'
                    ? counts.pinned
                    : item.id === 'favorites'
                      ? counts.favorites
                      : null;
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => {
                      setActiveCollectionId(null);
                      dispatch(setActiveNav(item.id));
                    }}
                    className={cn(
                      'cv-focus flex w-full items-center justify-between rounded-[8px] px-2.5 py-2 text-[13px] font-medium transition-colors',
                      active
                        ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                        : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                    )}
                  >
                    <span className="flex items-center gap-2.5">
                      <Icon className="h-4 w-4" />
                      {item.label}
                    </span>
                    {count !== null && count > 0 && (
                      <span className="rounded-full bg-[var(--raised)] px-2 py-0.5 text-[11px] font-semibold text-[var(--muted)]">
                        {count}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>

            <div className="mt-5 mb-1.5 flex items-center justify-between px-2.5">
              <span className="text-[11px] font-semibold text-[var(--muted)]">Collections</span>
            </div>
            <div className="space-y-0.5">
              {collections.map((col) => {
                const active = activeCollectionId === col.id && !isSettings && !isSnippets;
                return (
                  <div
                    key={col.id}
                    className={cn(
                      'group flex items-center justify-between rounded-[8px] px-2.5 py-1.5 text-[13px] font-medium transition-colors',
                      active
                        ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                        : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                    )}
                  >
                    <button
                      type="button"
                      onClick={() => {
                        setActiveCollectionId(col.id);
                        dispatch(setActiveNav('history'));
                      }}
                      className="cv-focus flex min-w-0 flex-1 items-center gap-2.5 text-left"
                    >
                      <Folder className="h-4 w-4 shrink-0" />
                      <span className="truncate">{col.name}</span>
                    </button>
                    <div className="flex items-center gap-1">
                      <span className="text-[11px] text-[var(--muted)]">{col.itemCount}</span>
                      <button
                        type="button"
                        aria-label={`Delete collection ${col.name}`}
                        onClick={() => {
                          void ipc.deleteCollection(col.id).then(() => {
                            if (activeCollectionId === col.id) setActiveCollectionId(null);
                            void refreshMeta();
                          });
                        }}
                        className="opacity-0 hover:text-[var(--danger)] group-hover:opacity-100"
                      >
                        <X className="h-3 w-3" />
                      </button>
                    </div>
                  </div>
                );
              })}
              <form
                className="flex items-center gap-1 px-2 pt-1"
                onSubmit={(e) => {
                  e.preventDefault();
                  const name = newCollectionName.trim();
                  if (!name) return;
                  void ipc.createCollection(name, '#8878FA').then(() => {
                    setNewCollectionName('');
                    void refreshMeta();
                  });
                }}
              >
                <input
                  type="text"
                  value={newCollectionName}
                  onChange={(e) => setNewCollectionName(e.target.value)}
                  placeholder="New collection…"
                  aria-label="New collection name"
                  className="cv-focus min-w-0 flex-1 rounded-[6px] border border-[var(--border)] bg-[var(--canvas)] px-2 py-1 text-[11.5px] text-[var(--text)] placeholder-[var(--muted)]"
                />
                <button
                  type="submit"
                  aria-label="Create collection"
                  className="cv-focus rounded-[6px] p-1 text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]"
                >
                  <Plus className="h-3.5 w-3.5" />
                </button>
              </form>
            </div>

            <div className="mt-5 mb-1.5 px-2.5 text-[11px] font-semibold text-[var(--muted)]">
              Types
            </div>
            <div className="space-y-0.5">
              {NAV_TYPES.map((item) => {
                const Icon = item.icon;
                const active = ui.activeNav === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    onClick={() => {
                      setActiveCollectionId(null);
                      dispatch(setActiveNav(item.id));
                    }}
                    className={cn(
                      'cv-focus flex w-full items-center gap-2.5 rounded-[8px] px-2.5 py-1.5 text-[13px] font-medium transition-colors',
                      active
                        ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                        : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                    )}
                  >
                    <Icon className="h-4 w-4" />
                    {item.label}
                  </button>
                );
              })}
            </div>

            <div className="mt-5 border-t border-[var(--border)] pt-3 space-y-0.5">
              <button
                type="button"
                onClick={() => dispatch(setActiveNav('trash'))}
                className={cn(
                  'cv-focus flex w-full items-center justify-between rounded-[8px] px-2.5 py-2 text-[13px] font-medium transition-colors',
                  isTrash
                    ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                    : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                )}
              >
                <span className="flex items-center gap-2.5">
                  <Trash2 className="h-4 w-4" />
                  Trash
                </span>
                {counts.trash > 0 && (
                  <span className="rounded-full bg-[var(--raised)] px-2 py-0.5 text-[11px] font-semibold text-[var(--muted)]">
                    {counts.trash}
                  </span>
                )}
              </button>
              <button
                type="button"
                onClick={() => dispatch(setActiveNav('settings'))}
                className={cn(
                  'cv-focus flex w-full items-center gap-2.5 rounded-[8px] px-2.5 py-2 text-[13px] font-medium transition-colors',
                  isSettings
                    ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                    : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                )}
              >
                <Settings className="h-4 w-4" />
                Settings
              </button>
            </div>
          </nav>
        </aside>

        {/* Active surface */}
        {isSettings ? (
          <SettingsView
            tab={ui.settingsTab}
            settings={settings}
            status={status}
            onTabChange={(t) => dispatch(setSettingsTab(t))}
            onUpdateSettings={(next) => void handleUpdateSettings(next)}
            onSetPaused={(p) => void ipc.setPaused(p).then(setStatus)}
            onSetPrivateMode={(p) => void ipc.setPrivateMode(p).then(setStatus)}
            onFullReset={() => {
              void ipc.fullReset().then(() => {
                toast('success', 'All local ClipVault data has been reset.');
                void refreshMeta();
                void loadList();
              });
            }}
            onToast={toast}
          />
        ) : isSnippets ? (
          <SnippetsView onToast={toast} />
        ) : isRules ? (
          <RulesView onToast={toast} />
        ) : isStats ? (
          <StatsView onToast={toast} />
        ) : (
          <div className="flex min-w-0 flex-1 overflow-hidden">
            <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
              {/* Date & Source quick filter strip + Bulk action bar */}
              {!isTrash && (
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border)]/60 bg-[var(--surface)]/40 px-5 py-1.5 text-[11.5px]">
                  <div className="flex items-center gap-1.5">
                    {(['all', 'today', '7d'] as const).map((r) => (
                      <button
                        key={r}
                        type="button"
                        onClick={() => setDateRange(r)}
                        className={cn(
                          'cv-focus rounded-full px-2.5 py-0.5 font-medium transition-colors',
                          dateRange === r
                            ? 'bg-[var(--primary-soft)] text-[var(--primary)]'
                            : 'text-[var(--muted)] hover:bg-[var(--raised)] hover:text-[var(--text)]',
                        )}
                      >
                        {r === 'all' ? 'All time' : r === 'today' ? 'Today' : 'Last 7 days'}
                      </button>
                    ))}
                    {availableSources.length > 0 && (
                      <select
                        aria-label="Filter by source app"
                        value={sourceAppFilter}
                        onChange={(e) => setSourceAppFilter(e.target.value)}
                        className="cv-focus ml-1 rounded-[6px] border border-[var(--border)] bg-[var(--canvas)] px-2 py-0.5 text-[11.5px] text-[var(--text)]"
                      >
                        <option value="">All apps</option>
                        {availableSources.map((src) => (
                          <option key={src} value={src}>
                            {src}
                          </option>
                        ))}
                      </select>
                    )}

                    {/* Saved filter presets */}
                    {savedFilters.map((preset) => (
                      <span
                        key={preset.id}
                        className="inline-flex items-center gap-1 rounded-full border border-[var(--border)] bg-[var(--canvas)] px-2 py-0.5 text-[11px] text-[var(--muted)]"
                      >
                        <button
                          type="button"
                          onClick={() => {
                            setDateRange(preset.dateRange);
                            setSourceAppFilter(preset.sourceApp);
                            dispatch(setFormatFilter(preset.formatFilter));
                            dispatch(setSearchMode(preset.searchMode));
                            dispatch(setSearchQuery(preset.searchQuery));
                          }}
                          className="cv-focus hover:text-[var(--primary)]"
                          title="Apply saved filter"
                        >
                          {preset.name}
                        </button>
                        <button
                          type="button"
                          aria-label={`Remove saved filter ${preset.name}`}
                          onClick={() => {
                            const next = savedFilters.filter((f) => f.id !== preset.id);
                            setSavedFilters(next);
                            try {
                              window.localStorage.setItem('clipvault.savedFilters.v1', JSON.stringify(next));
                            } catch {
                              // ignore storage quota errors
                            }
                          }}
                          className="hover:text-[var(--danger)]"
                        >
                          <X className="h-2.5 w-2.5" />
                        </button>
                      </span>
                    ))}

                    {(dateRange !== 'all' || sourceAppFilter || ui.formatFilter || ui.searchQuery.trim()) && (
                      <button
                        type="button"
                        onClick={() => {
                          const label =
                            [
                              ui.formatFilter ? formatKindLabel(ui.formatFilter) : '',
                              sourceAppFilter || '',
                              dateRange === 'today' ? 'Today' : dateRange === '7d' ? '7d' : '',
                              ui.searchQuery.trim().slice(0, 14),
                            ]
                              .filter(Boolean)
                              .join(' · ') || 'Saved filter';
                          const next = [
                            ...savedFilters,
                            {
                              id: String(Date.now()),
                              name: label,
                              dateRange,
                              sourceApp: sourceAppFilter,
                              formatFilter: ui.formatFilter,
                              searchQuery: ui.searchQuery,
                              searchMode: ui.searchMode,
                            },
                          ].slice(-6);
                          setSavedFilters(next);
                          try {
                            window.localStorage.setItem('clipvault.savedFilters.v1', JSON.stringify(next));
                          } catch {
                            // ignore storage quota errors
                          }
                          toast('success', `Saved filter "${label}".`);
                        }}
                        className="cv-focus inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium text-[var(--primary)] hover:bg-[var(--primary-soft)]"
                        title="Save current filter preset"
                      >
                        <BookmarkPlus className="h-3 w-3" />
                        Save filter
                      </button>
                    )}
                  </div>

                  {bulkIds.length > 0 && (
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-[var(--primary)]">
                        {bulkIds.length} selected
                      </span>
                      <button
                        type="button"
                        onClick={() => {
                          void Promise.all(bulkIds.map((id) => ipc.pinItem(id, true))).then(() => {
                            toast('success', `Pinned ${bulkIds.length} items.`);
                            setBulkIds([]);
                          });
                        }}
                        className="cv-focus rounded bg-[var(--raised)] px-2 py-0.5 font-medium text-[var(--text)] hover:text-[var(--primary)]"
                      >
                        Pin
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          void ipc.deleteItems(bulkIds).then(() => {
                            toast('info', `Moved ${bulkIds.length} items to Trash.`);
                            setBulkIds([]);
                            dispatch(setSelectedItemId(null));
                          });
                        }}
                        className="cv-focus rounded bg-[var(--danger-soft)] px-2 py-0.5 font-medium text-[var(--danger)]"
                      >
                        Delete
                      </button>
                      <button
                        type="button"
                        onClick={() => setBulkIds([])}
                        className="cv-focus text-[var(--muted)] hover:text-[var(--text)]"
                      >
                        Clear
                      </button>
                    </div>
                  )}
                </div>
              )}

              <HistoryView
                title={pageTitle}
                items={items}
                totalCount={totalCount}
                selectedId={ui.selectedItemId}
                searchQuery={ui.searchQuery}
                regexMode={ui.searchMode === 'regex'}
                regexError={regexError}
                caseSensitive={ui.caseSensitive}
                formatFilter={ui.formatFilter}
                sortBy={ui.sortBy}
                isTrash={isTrash}
                compact={settings.density === 'compact'}
                loading={loadingList}
                onSelect={(id) => dispatch(setSelectedItemId(id))}
                onSearchChange={(q) => dispatch(setSearchQuery(q))}
                onToggleRegex={() =>
                  dispatch(setSearchMode(ui.searchMode === 'regex' ? 'literal' : 'regex'))
                }
                onToggleCaseSensitive={() => dispatch(setCaseSensitive(!ui.caseSensitive))}
                onFormatFilterChange={(k) => dispatch(setFormatFilter(k))}
                onSortChange={(s) => dispatch(setSortBy(s))}
                onResetFilters={() => {
                  setDateRange('all');
                  setSourceAppFilter('');
                  setBulkIds([]);
                  dispatch(resetFilters());
                }}
                onPin={(id, next) =>
                  void ipc.pinItem(id, next).then(() => {
                    toast('success', next ? 'Pinned item.' : 'Unpinned item.');
                  })
                }
                onFavorite={(id, next) => void ipc.favoriteItem(id, next)}
                onDelete={(id) =>
                  void ipc.deleteItems([id]).then(() => {
                    if (ui.selectedItemId === id) dispatch(setSelectedItemId(null));
                    toast('info', 'Moved item to Trash.');
                  })
                }
                onEmptyTrash={() =>
                  void ipc.emptyTrash().then(() => {
                    dispatch(setSelectedItemId(null));
                    toast('success', 'Trash emptied.');
                  })
                }
                onClearUnpinned={() =>
                  void ipc.clearUnpinned().then(() => {
                    dispatch(setSelectedItemId(null));
                    toast('info', 'Moved unpinned items to Trash.');
                  })
                }
                bulkIds={bulkIds}
                onToggleBulkId={toggleBulkId}
              />
            </div>

            {/* Fixed side-by-side Inspector pane on wide viewports (>= 1024 px) */}
            <div className="hidden w-[380px] shrink-0 lg:block xl:w-[420px]">
              <ItemInspector
                detail={detail}
                collections={collections}
                loading={loadingDetail}
                isTrash={isTrash}
                onCopy={(id) =>
                  void ipc.copyItem(id, 'normal').then((res) => toast('success', res.message))
                }
                onPaste={(id, mode) =>
                  void ipc.pasteItem(id, mode).then((res) => toast('info', res.message))
                }
                onPin={(id, next) => void ipc.pinItem(id, next)}
                onFavorite={(id, next) => void ipc.favoriteItem(id, next)}
                onDelete={(id) =>
                  void ipc.deleteItems([id]).then(() => {
                    dispatch(setSelectedItemId(null));
                    toast('info', 'Moved item to Trash.');
                  })
                }
                onRestore={(id) =>
                  void ipc.restoreFromTrash([id]).then(() => {
                    dispatch(setSelectedItemId(null));
                    toast('success', 'Restored from Trash.');
                  })
                }
                onPurge={(id) =>
                  void ipc.deletePermanently([id]).then(() => {
                    dispatch(setSelectedItemId(null));
                    toast('info', 'Deleted permanently.');
                  })
                }
                onCollectionsChanged={() => void refreshMeta()}
              />
            </div>

            {/* Responsive overlay Inspector drawer on narrow windows (< 1024 px) */}
            {ui.selectedItemId && detail && (
              <div className="fixed inset-y-0 right-0 z-40 w-[min(420px,92vw)] shadow-[var(--shadow)] lg:hidden">
                <button
                  type="button"
                  aria-label="Close inspector drawer"
                  onClick={() => dispatch(setSelectedItemId(null))}
                  className="cv-focus absolute right-3 top-3 z-50 rounded-full border border-[var(--border)] bg-[var(--raised)] p-1 text-[var(--muted)] hover:text-[var(--text)]"
                >
                  <X className="h-4 w-4" />
                </button>
                <ItemInspector
                  detail={detail}
                  collections={collections}
                  loading={loadingDetail}
                  isTrash={isTrash}
                  onCopy={(id) =>
                    void ipc.copyItem(id, 'normal').then((res) => toast('success', res.message))
                  }
                  onPaste={(id, mode) =>
                    void ipc.pasteItem(id, mode).then((res) => toast('info', res.message))
                  }
                  onPin={(id, next) => void ipc.pinItem(id, next)}
                  onFavorite={(id, next) => void ipc.favoriteItem(id, next)}
                  onDelete={(id) =>
                    void ipc.deleteItems([id]).then(() => {
                      dispatch(setSelectedItemId(null));
                      toast('info', 'Moved item to Trash.');
                    })
                  }
                  onRestore={(id) =>
                    void ipc.restoreFromTrash([id]).then(() => {
                      dispatch(setSelectedItemId(null));
                      toast('success', 'Restored from Trash.');
                    })
                  }
                  onPurge={(id) =>
                    void ipc.deletePermanently([id]).then(() => {
                      dispatch(setSelectedItemId(null));
                      toast('info', 'Deleted permanently.');
                    })
                  }
                  onCollectionsChanged={() => void refreshMeta()}
                />
              </div>
            )}
          </div>
        )}
      </div>

      {/* Status strip */}
      <footer className="flex h-[32px] shrink-0 items-center justify-between border-t border-[var(--border)] bg-[var(--surface)] px-4 text-[11.5px] text-[var(--muted)]">
        <div className="flex items-center gap-4">
          <button
            type="button"
            onClick={() => void ipc.setPaused(!status.paused).then(setStatus)}
            className="cv-focus inline-flex items-center gap-1.5 hover:text-[var(--text)]"
          >
            {status.state === 'active' ? (
              <>
                <span className="h-2 w-2 rounded-full bg-[var(--success)]" />
                <span>Monitoring active</span>
              </>
            ) : status.state === 'private' ? (
              <>
                <EyeOff className="h-3.5 w-3.5 text-[var(--warning)]" />
                <span>Private mode</span>
              </>
            ) : (
              <>
                <PauseCircle className="h-3.5 w-3.5 text-[var(--warning)]" />
                <span>{status.consentGranted ? 'Paused' : 'Monitoring off'}</span>
              </>
            )}
          </button>

          <span className="inline-flex items-center gap-1">
            <ShieldCheck className="h-3.5 w-3.5 text-[var(--success)]" />
            100% local
          </span>

          <button
            type="button"
            onClick={() => {
              void ipc.lockVault().then((next) => {
                setVaultStatus(next);
                setItems([]);
                setDetail(null);
              });
            }}
            className="cv-focus inline-flex items-center gap-1 hover:text-[var(--text)]"
            title="Lock vault and hide all clipboard previews"
          >
            <Lock className="h-3 w-3" />
            Lock
          </button>
        </div>

        <div className="flex items-center gap-4">
          {!isSettings && !isStats && !isRules && <span>{totalCount.toLocaleString()} items</span>}
          <span>{settings.shortcutQuickPaste}</span>
        </div>
      </footer>

      {/* Toast */}
      {ui.toast && (
        <div
          role="status"
          className={cn(
            'fixed bottom-11 right-5 z-50 rounded-[9px] border px-3.5 py-2 text-[12.5px] font-medium shadow-[var(--shadow)]',
            ui.toast.kind === 'error'
              ? 'border-[var(--danger)]/40 bg-[var(--surface)] text-[var(--danger)]'
              : ui.toast.kind === 'success'
                ? 'border-[var(--success)]/40 bg-[var(--surface)] text-[var(--success)]'
                : 'border-[var(--border)] bg-[var(--raised)] text-[var(--text)]',
          )}
        >
          {ui.toast.text}
        </div>
      )}
    </div>
  );
}
