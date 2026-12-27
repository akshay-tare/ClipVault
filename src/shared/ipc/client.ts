import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type {
  AppSettings,
  AutomationRule,
  AutomationRuleInput,
  BackupRestoreResult,
  BackupSummary,
  ClipboardItemDetail,
  CollectionItem,
  HistoryFilter,
  HistoryPage,
  MonitoringStatus,
  PasteMode,
  PasteResult,
  PlatformCapabilities,
  PrivacyExclusion,
  RegexValidation,
  RevisionEvent,
  SearchRequest,
  SearchResult,
  ShortcutStatus,
  SnippetItem,
  StorageUsage,
  TransformKind,
  UsageStats,
  VaultStatus,
} from '@/entities/types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function getWindowLabel(): 'main' | 'quick-paste' {
  if (!isTauriRuntime()) {
    const params = new URLSearchParams(window.location.search);
    return params.get('window') === 'quick-paste' ? 'quick-paste' : 'main';
  }
  const label = getCurrentWindow().label;
  return label === 'quick-paste' ? 'quick-paste' : 'main';
}

// ---------------------------------------------------------------------------
// In-memory browser preview fallback (never persisted to localStorage)
// ---------------------------------------------------------------------------
const now = Date.now();
let mockRevision = 1;
let mockSettings: AppSettings = {
  consentGranted: true,
  theme: 'dark',
  density: 'comfortable',
  reducedMotion: false,
  launchAtLogin: false,
  startMinimized: false,
  closeToTray: true,
  captureText: true,
  captureImages: true,
  captureFiles: true,
  keepDuplicates: false,
  skipLikelyCredentials: true,
  ignoreConfidentialClipboard: true,
  strictExclusion: false,
  retentionDays: 30,
  maxItems: 10000,
  quotaMb: 1024,
  maxTextBytes: 2 * 1024 * 1024,
  maxImageBytes: 25 * 1024 * 1024,
  trashExpiryDays: 7,
  shortcutQuickPaste: 'Ctrl+Shift+Space',
  shortcutHistory: 'Ctrl+Shift+H',
  shortcutPinCurrent: 'Ctrl+Shift+P',
  shortcutToggleMonitoring: 'Ctrl+Shift+X',
  revision: mockRevision,
};
let mockPaused = false;
let mockPrivate = false;
let mockExclusions: PrivacyExclusion[] = [];
const mockRules: AutomationRule[] = [
  {
    id: 'rule-utm',
    name: 'Clean tracking params from links',
    enabled: true,
    matchFormatKind: 'url',
    matchSourceApp: null,
    matchPattern: 'utm_',
    matchIsRegex: false,
    actionSkip: false,
    actionPin: false,
    actionFavorite: false,
    actionTag: 'clean-link',
    actionTransform: 'url_clean',
    priority: 10,
    createdAt: now - 86_400_000,
    updatedAt: now - 86_400_000,
  },
];

interface MockRecord extends ClipboardItemDetail {
  id: string;
}

const mockItems: MockRecord[] = [
  {
    id: 'demo-1',
    mimeType: 'text/plain; charset=utf-8',
    textContent:
      'const client = await connect();\nawait client.sync();\nconst users = await client.users.list({\n  limit: 50,\n  active: true\n});\nreturn users;',
    imageDataUrl: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    summary: {
      id: 'demo-1',
      formatKind: 'code',
      title: 'const client = await connect();',
      previewText: 'const client = await connect(); await client.sync(); const users = await...',
      sizeBytes: 124,
      charCount: 124,
      capturedAt: now - 1000 * 60 * 4,
      lastCopiedAt: now - 1000 * 60 * 4,
      lastUsedAt: now - 1000 * 60 * 2,
      copyCount: 2,
      useCount: 3,
      sourceApp: 'Visual Studio Code',
      isPinned: true,
      isFavorite: true,
      isSensitive: false,
      deletedAt: null,
    },
  },
  {
    id: 'demo-2',
    mimeType: 'text/uri-list',
    textContent: 'https://docs.example.com/setup',
    imageDataUrl: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    summary: {
      id: 'demo-2',
      formatKind: 'url',
      title: 'https://docs.example.com/setup',
      previewText: 'https://docs.example.com/setup',
      sizeBytes: 30,
      charCount: 30,
      capturedAt: now - 1000 * 60 * 18,
      lastCopiedAt: now - 1000 * 60 * 18,
      lastUsedAt: null,
      copyCount: 1,
      useCount: 0,
      sourceApp: 'Microsoft Edge',
      isPinned: false,
      isFavorite: false,
      isSensitive: false,
      deletedAt: null,
    },
  },
  {
    id: 'demo-3',
    mimeType: 'text/plain',
    textContent:
      'Meeting notes — design sprint\n- Finalize Midnight Violet tokens\n- Review Quick Paste keyboard map\n- Verify offline SQLite migrations',
    imageDataUrl: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    summary: {
      id: 'demo-3',
      formatKind: 'text',
      title: 'Meeting notes — design sprint',
      previewText: 'Finalize Midnight Violet tokens · Review Quick Paste keyboard map',
      sizeBytes: 132,
      charCount: 132,
      capturedAt: now - 1000 * 60 * 60 * 2,
      lastCopiedAt: now - 1000 * 60 * 60 * 2,
      lastUsedAt: null,
      copyCount: 1,
      useCount: 0,
      sourceApp: 'OneNote',
      isPinned: false,
      isFavorite: true,
      isSensitive: false,
      deletedAt: null,
    },
  },
  {
    id: 'demo-4',
    mimeType: 'text/plain; charset=utf-8',
    textContent: 'cargo test --all-targets',
    imageDataUrl: null,
    imageWidth: null,
    imageHeight: null,
    filePaths: [],
    summary: {
      id: 'demo-4',
      formatKind: 'code',
      title: 'cargo test --all-targets',
      previewText: 'cargo test --all-targets',
      sizeBytes: 24,
      charCount: 24,
      capturedAt: now - 1000 * 60 * 60 * 26,
      lastCopiedAt: now - 1000 * 60 * 60 * 26,
      lastUsedAt: now - 1000 * 60 * 30,
      copyCount: 4,
      useCount: 6,
      sourceApp: 'Windows Terminal',
      isPinned: true,
      isFavorite: false,
      isSensitive: false,
      deletedAt: null,
    },
  },
];

const listeners = new Map<string, Set<(ev: RevisionEvent) => void>>();

function notifyMock(channel: string, reason: string) {
  mockRevision += 1;
  const set = listeners.get(channel);
  if (set) {
    set.forEach((cb) => cb({ revision: mockRevision, reason }));
  }
}

function filterMock(filters: HistoryFilter, trashed: boolean) {
  let list = mockItems.filter((i) => (trashed ? i.summary.deletedAt !== null : i.summary.deletedAt === null));
  if (filters.pinnedOnly) list = list.filter((i) => i.summary.isPinned);
  if (filters.favoritesOnly) list = list.filter((i) => i.summary.isFavorite);
  if (filters.formatKinds && filters.formatKinds.length > 0) {
    list = list.filter((i) => filters.formatKinds!.includes(i.summary.formatKind));
  }
  if (filters.sourceApp) {
    list = list.filter((i) => i.summary.sourceApp === filters.sourceApp);
  }
  const sortBy = filters.sortBy ?? 'newest';
  list.sort((a, b) => {
    if (sortBy === 'oldest') return a.summary.lastCopiedAt - b.summary.lastCopiedAt;
    if (sortBy === 'last_used') return (b.summary.lastUsedAt ?? 0) - (a.summary.lastUsedAt ?? 0);
    if (sortBy === 'most_used') return b.summary.useCount - a.summary.useCount;
    return b.summary.lastCopiedAt - a.summary.lastCopiedAt;
  });
  return list;
}

export const ipc = {
  async listHistory(filters: HistoryFilter = {}): Promise<HistoryPage> {
    if (isTauriRuntime()) return invoke('history_list', { filters });
    const items = filterMock(filters, false).map((i) => i.summary);
    return { items, nextCursor: null, totalCount: items.length, revision: mockRevision };
  },

  async getItem(itemId: string): Promise<ClipboardItemDetail> {
    if (isTauriRuntime()) return invoke('history_get', { itemId });
    const found = mockItems.find((i) => i.id === itemId);
    if (!found) throw new Error('Item not found');
    return found;
  },

  async pinItem(itemId: string, desired: boolean): Promise<number> {
    if (isTauriRuntime()) return invoke('history_pin', { itemId, desired });
    const found = mockItems.find((i) => i.id === itemId);
    if (found) found.summary.isPinned = desired;
    notifyMock('history:changed', 'pin');
    return mockRevision;
  },

  async favoriteItem(itemId: string, desired: boolean): Promise<number> {
    if (isTauriRuntime()) return invoke('history_favorite', { itemId, desired });
    const found = mockItems.find((i) => i.id === itemId);
    if (found) found.summary.isFavorite = desired;
    notifyMock('history:changed', 'favorite');
    return mockRevision;
  },

  async deleteItems(itemIds: string[]): Promise<number> {
    if (isTauriRuntime()) return invoke('history_delete', { itemIds });
    const ts = Date.now();
    for (const id of itemIds) {
      const found = mockItems.find((i) => i.id === id);
      if (found) found.summary.deletedAt = ts;
    }
    notifyMock('history:changed', 'delete');
    return mockRevision;
  },

  async clearUnpinned(): Promise<number> {
    if (isTauriRuntime()) return invoke('history_clear_unpinned');
    const ts = Date.now();
    for (const item of mockItems) {
      if (!item.summary.isPinned && item.summary.deletedAt === null) {
        item.summary.deletedAt = ts;
      }
    }
    notifyMock('history:changed', 'clear_unpinned');
    return mockRevision;
  },

  async searchItems(request: SearchRequest): Promise<SearchResult> {
    if (isTauriRuntime()) return invoke('search_items', { request });
    const q = request.query.trim();
    let list = filterMock(request.filters, false);
    if (q) {
      if (request.mode === 'regex') {
        const re = new RegExp(q, request.caseSensitive ? '' : 'i');
        list = list.filter(
          (i) =>
            re.test(i.summary.title) ||
            re.test(i.summary.previewText) ||
            (i.textContent ? re.test(i.textContent) : false),
        );
      } else {
        const needle = request.caseSensitive ? q : q.toLowerCase();
        list = list.filter((i) => {
          const hay = `${i.summary.title}\n${i.textContent ?? ''}\n${i.summary.sourceApp ?? ''}`;
          return (request.caseSensitive ? hay : hay.toLowerCase()).includes(needle);
        });
      }
    }
    return {
      page: {
        items: list.map((i) => i.summary),
        nextCursor: null,
        totalCount: list.length,
        revision: mockRevision,
      },
      requestId: request.requestId ?? null,
      elapsedMs: 1,
      truncatedScan: false,
    };
  },

  async validateRegex(pattern: string, caseSensitive: boolean): Promise<RegexValidation> {
    if (isTauriRuntime()) return invoke('search_validate_regex', { pattern, caseSensitive });
    if (!pattern.trim()) return { valid: true, error: null };
    try {
      new RegExp(pattern, caseSensitive ? '' : 'i');
      return { valid: true, error: null };
    } catch (e) {
      return { valid: false, error: e instanceof Error ? e.message : 'Invalid regex' };
    }
  },

  async copyItem(itemId: string, mode: PasteMode = 'normal'): Promise<PasteResult> {
    if (isTauriRuntime()) return invoke('copy_item', { itemId, mode });
    const found = mockItems.find((i) => i.id === itemId);
    if (found && navigator.clipboard) {
      await navigator.clipboard.writeText(found.textContent ?? found.summary.previewText).catch(() => {});
    }
    return { outcome: 'copied_fallback', message: 'Copied to clipboard.', revision: mockRevision };
  },

  async pasteItem(itemId: string, mode: PasteMode = 'normal'): Promise<PasteResult> {
    if (isTauriRuntime()) return invoke('paste_item', { itemId, mode });
    await ipc.copyItem(itemId, mode);
    return {
      outcome: 'copied_fallback',
      message: 'Preview mode: item copied to clipboard for manual paste.',
      revision: mockRevision,
    };
  },

  async getMonitoringStatus(): Promise<MonitoringStatus> {
    if (isTauriRuntime()) return invoke('monitoring_status');
    return {
      state: !mockSettings.consentGranted
        ? 'idle'
        : mockPrivate
          ? 'private'
          : mockPaused
            ? 'paused'
            : 'active',
      consentGranted: mockSettings.consentGranted,
      paused: mockPaused,
      privateMode: mockPrivate,
      skippedCount: 0,
      reason: null,
      revision: mockRevision,
    };
  },

  async setPaused(paused: boolean): Promise<MonitoringStatus> {
    if (isTauriRuntime()) return invoke('monitoring_set_paused', { paused });
    mockPaused = paused;
    notifyMock('monitoring:changed', 'paused');
    return ipc.getMonitoringStatus();
  },

  async setPrivateMode(privateMode: boolean): Promise<MonitoringStatus> {
    if (isTauriRuntime()) return invoke('monitoring_set_private_mode', { privateMode });
    mockPrivate = privateMode;
    notifyMock('monitoring:changed', 'private');
    return ipc.getMonitoringStatus();
  },

  async getSettings(): Promise<AppSettings> {
    if (isTauriRuntime()) return invoke('settings_get');
    return { ...mockSettings, revision: mockRevision };
  },

  async updateSettings(settings: AppSettings): Promise<AppSettings> {
    if (isTauriRuntime()) return invoke('settings_update', { settings });
    mockSettings = { ...settings };
    notifyMock('settings:changed', 'updated');
    notifyMock('monitoring:changed', 'updated');
    return { ...mockSettings, revision: mockRevision };
  },

  async getShortcutStatuses(): Promise<ShortcutStatus[]> {
    if (isTauriRuntime()) return invoke('shortcuts_status');
    return [
      { action: 'quick_paste', binding: mockSettings.shortcutQuickPaste, registered: true, error: null },
      { action: 'history', binding: mockSettings.shortcutHistory, registered: true, error: null },
      { action: 'toggle_monitoring', binding: mockSettings.shortcutToggleMonitoring, registered: true, error: null },
    ];
  },

  async listExclusions(): Promise<PrivacyExclusion[]> {
    if (isTauriRuntime()) return invoke('privacy_exclusions_list');
    return [...mockExclusions];
  },

  async addExclusion(appKey: string, displayName: string): Promise<PrivacyExclusion> {
    if (isTauriRuntime()) return invoke('privacy_exclusions_add', { appKey, displayName });
    const entry: PrivacyExclusion = {
      id: Date.now(),
      platform: 'browser',
      appKey,
      displayName,
      enabled: true,
    };
    mockExclusions = [...mockExclusions, entry];
    notifyMock('settings:changed', 'exclusion_added');
    return entry;
  },

  async removeExclusion(id: number): Promise<number> {
    if (isTauriRuntime()) return invoke('privacy_exclusions_remove', { id });
    mockExclusions = mockExclusions.filter((e) => e.id !== id);
    notifyMock('settings:changed', 'exclusion_removed');
    return mockRevision;
  },

  async listTrash(filters: HistoryFilter = {}): Promise<HistoryPage> {
    if (isTauriRuntime()) return invoke('trash_list', { filters });
    const items = filterMock(filters, true).map((i) => i.summary);
    return { items, nextCursor: null, totalCount: items.length, revision: mockRevision };
  },

  async restoreFromTrash(itemIds: string[]): Promise<number> {
    if (isTauriRuntime()) return invoke('trash_restore', { itemIds });
    for (const id of itemIds) {
      const found = mockItems.find((i) => i.id === id);
      if (found) found.summary.deletedAt = null;
    }
    notifyMock('history:changed', 'restore');
    return mockRevision;
  },

  async deletePermanently(itemIds: string[]): Promise<number> {
    if (isTauriRuntime()) return invoke('trash_delete_permanently', { itemIds });
    for (const id of itemIds) {
      const idx = mockItems.findIndex((i) => i.id === id);
      if (idx >= 0) mockItems.splice(idx, 1);
    }
    notifyMock('history:changed', 'purge');
    return mockRevision;
  },

  async emptyTrash(): Promise<number> {
    if (isTauriRuntime()) return invoke('trash_empty');
    for (let i = mockItems.length - 1; i >= 0; i -= 1) {
      if (mockItems[i].summary.deletedAt !== null) mockItems.splice(i, 1);
    }
    notifyMock('history:changed', 'empty_trash');
    return mockRevision;
  },

  async getStorageUsage(): Promise<StorageUsage> {
    if (isTauriRuntime()) return invoke('storage_usage');
    const active = mockItems.filter((i) => i.summary.deletedAt === null);
    return {
      totalBytes: 42_000,
      databaseBytes: 42_000,
      attachmentsBytes: 0,
      activeItems: active.length,
      pinnedItems: active.filter((i) => i.summary.isPinned).length,
      favoriteItems: active.filter((i) => i.summary.isFavorite).length,
      trashedItems: mockItems.length - active.length,
      quotaBytes: mockSettings.quotaMb * 1024 * 1024,
    };
  },

  async getUsageStats(): Promise<UsageStats> {
    if (isTauriRuntime()) return invoke('get_usage_stats');
    const active = mockItems.filter((i) => i.summary.deletedAt === null);
    const typeCounts = new Map<string, number>();
    const appCounts = new Map<string, number>();
    for (const item of active) {
      typeCounts.set(item.summary.formatKind, (typeCounts.get(item.summary.formatKind) ?? 0) + 1);
      const app = item.summary.sourceApp?.trim() || 'Unknown';
      appCounts.set(app, (appCounts.get(app) ?? 0) + 1);
    }
    const dayMs = 86_400_000;
    const startOfToday = Date.now() - (Date.now() % dayMs);
    const dailyActivity = Array.from({ length: 14 }, (_, i) => {
      const offset = i - 13;
      const dayStart = startOfToday + offset * dayMs;
      const dayEnd = dayStart + dayMs;
      const count = active.filter(
        (x) => x.summary.capturedAt >= dayStart && x.summary.capturedAt < dayEnd,
      ).length;
      return {
        dayLabel: offset === 0 ? 'Today' : `${offset}d`,
        dayOffset: offset,
        count,
      };
    });
    return {
      totalItems: active.length,
      pinnedItems: active.filter((i) => i.summary.isPinned).length,
      favoriteItems: active.filter((i) => i.summary.isFavorite).length,
      sensitiveItems: active.filter((i) => i.summary.isSensitive).length,
      totalCopies: active.reduce((sum, i) => sum + i.summary.copyCount, 0),
      totalUses: active.reduce((sum, i) => sum + i.summary.useCount, 0),
      storageBytes: 42_000,
      capturedToday: dailyActivity[13]?.count ?? 0,
      capturedLast7Days: active.filter((i) => i.summary.capturedAt >= Date.now() - 7 * dayMs).length,
      capturedLast30Days: active.filter((i) => i.summary.capturedAt >= Date.now() - 30 * dayMs).length,
      byType: Array.from(typeCounts.entries())
        .map(([formatKind, count]) => ({ formatKind: formatKind as UsageStats['byType'][number]['formatKind'], count }))
        .sort((a, b) => b.count - a.count),
      topApps: Array.from(appCounts.entries())
        .map(([appName, count]) => ({ appName, count }))
        .sort((a, b) => b.count - a.count)
        .slice(0, 8),
      dailyActivity,
    };
  },

  async exportBackup(destination: string, passphrase: string): Promise<BackupSummary> {
    return invoke('backup_export', { destination, passphrase });
  },

  async inspectBackup(source: string, passphrase: string): Promise<BackupSummary> {
    return invoke('backup_inspect', { source, passphrase });
  },

  async restoreBackup(source: string, passphrase: string): Promise<BackupRestoreResult> {
    return invoke('backup_restore', { source, passphrase });
  },

  async exportCsv(destination: string, includeSensitive = false): Promise<number> {
    return invoke('export_csv', { destination, includeSensitive });
  },

  async fullReset(): Promise<number> {
    if (isTauriRuntime()) return invoke('data_full_reset');
    mockItems.splice(0, mockItems.length);
    mockExclusions = [];
    notifyMock('history:changed', 'reset');
    return mockRevision;
  },

  async getPlatformCapabilities(): Promise<PlatformCapabilities> {
    if (isTauriRuntime()) return invoke('platform_capabilities');
    return {
      os: 'browser-preview',
      session: 'web',
      capture: { status: 'degraded', note: 'Running UI preview without native Tauri shell.' },
      sourceApp: { status: 'unavailable', note: 'Requires desktop runtime.' },
      globalShortcuts: { status: 'unavailable', note: 'Requires desktop runtime.' },
      focusRecovery: { status: 'unavailable', note: 'Requires desktop runtime.' },
      autoPaste: { status: 'unavailable', note: 'Uses manual clipboard copy in preview.' },
    };
  },

  async hideQuickPaste(): Promise<void> {
    if (isTauriRuntime()) await invoke('window_hide_quick_paste');
  },

  async openMainWindow(): Promise<void> {
    if (isTauriRuntime()) await invoke('window_open_main');
  },

  async listCollections(): Promise<CollectionItem[]> {
    if (isTauriRuntime()) return invoke('collections_list');
    return [];
  },

  async createCollection(name: string, color?: string): Promise<CollectionItem> {
    if (isTauriRuntime()) return invoke('collections_create', { name, color: color ?? null });
    return { id: String(Date.now()), name, color: color ?? null, itemCount: 0, createdAt: Date.now() };
  },

  async deleteCollection(id: string): Promise<number> {
    if (isTauriRuntime()) return invoke('collections_delete', { id });
    return mockRevision;
  },

  async listSnippets(): Promise<SnippetItem[]> {
    if (isTauriRuntime()) return invoke('snippets_list');
    return [
      {
        id: 'snip-1',
        title: 'Project kickoff email',
        body: 'Hi {{name}},\n\nSharing a quick summary for our {{project}} kickoff.\n\nBest,\n[Your Name]',
        tags: ['email', 'template'],
        variables: ['name', 'project'],
        isPinned: true,
        createdAt: Date.now() - 86_400_000,
        updatedAt: Date.now() - 86_400_000,
      },
    ];
  },

  async upsertSnippet(input: {
    id?: string | null;
    title: string;
    body: string;
    tags: string[];
    isPinned: boolean;
  }): Promise<SnippetItem> {
    if (isTauriRuntime()) {
      return invoke('snippets_upsert', {
        id: input.id ?? null,
        title: input.title,
        body: input.body,
        tags: input.tags,
        isPinned: input.isPinned,
      });
    }
    const vars = Array.from(input.body.matchAll(/\{\{\s*([a-zA-Z0-9_.-]+)\s*\}\}/g)).map((m) => m[1]);
    return {
      id: input.id ?? String(Date.now()),
      title: input.title,
      body: input.body,
      tags: input.tags,
      variables: Array.from(new Set(vars)),
      isPinned: input.isPinned,
      createdAt: Date.now(),
      updatedAt: Date.now(),
    };
  },

  async deleteSnippet(id: string): Promise<number> {
    if (isTauriRuntime()) return invoke('snippets_delete', { id });
    return mockRevision;
  },

  async renderSnippet(template: string, values: Record<string, string>): Promise<string> {
    if (isTauriRuntime()) return invoke('snippet_render', { template, values });
    return template.replace(/\{\{\s*([a-zA-Z0-9_.-]+)\s*\}\}/g, (match, key: string) => values[key] ?? match);
  },

  async transformText(input: string, kind: TransformKind): Promise<string> {
    if (isTauriRuntime()) return invoke('transform_text', { input, kind });
    if (kind === 'trim') return input.trim();
    if (kind === 'uppercase') return input.toUpperCase();
    if (kind === 'lowercase') return input.toLowerCase();
    return input;
  },

  async getItemCollections(itemId: string): Promise<string[]> {
    if (isTauriRuntime()) return invoke('item_collections_get', { itemId });
    return [];
  },

  async setItemCollection(itemId: string, collectionId: string, assigned: boolean): Promise<number> {
    if (isTauriRuntime()) return invoke('item_collection_set', { itemId, collectionId, assigned });
    return mockRevision;
  },

  async getItemTags(itemId: string): Promise<string[]> {
    if (isTauriRuntime()) return invoke('item_tags_get', { itemId });
    return [];
  },

  async addItemTag(itemId: string, tag: string): Promise<number> {
    if (isTauriRuntime()) return invoke('item_tag_add', { itemId, tag });
    return mockRevision;
  },

  async removeItemTag(itemId: string, tag: string): Promise<number> {
    if (isTauriRuntime()) return invoke('item_tag_remove', { itemId, tag });
    return mockRevision;
  },

  async listRules(): Promise<AutomationRule[]> {
    if (isTauriRuntime()) return invoke('rules_list');
    return [...mockRules];
  },

  async upsertRule(rule: AutomationRuleInput): Promise<AutomationRule> {
    if (isTauriRuntime()) return invoke('rules_upsert', { rule });
    const ts = Date.now();
    const existingIdx = rule.id ? mockRules.findIndex((r) => r.id === rule.id) : -1;
    const saved: AutomationRule = {
      id: rule.id ?? `rule-${ts}`,
      name: rule.name,
      enabled: rule.enabled,
      matchFormatKind: rule.matchFormatKind ?? null,
      matchSourceApp: rule.matchSourceApp ?? null,
      matchPattern: rule.matchPattern ?? null,
      matchIsRegex: rule.matchIsRegex,
      actionSkip: rule.actionSkip,
      actionPin: rule.actionPin,
      actionFavorite: rule.actionFavorite,
      actionTag: rule.actionTag ?? null,
      actionTransform: rule.actionTransform ?? null,
      priority: rule.priority,
      createdAt: existingIdx >= 0 ? mockRules[existingIdx].createdAt : ts,
      updatedAt: ts,
    };
    if (existingIdx >= 0) mockRules[existingIdx] = saved;
    else mockRules.push(saved);
    mockRules.sort((a, b) => a.priority - b.priority);
    notifyMock('settings:changed', 'rule_saved');
    return saved;
  },

  async toggleRule(id: string, enabled: boolean): Promise<number> {
    if (isTauriRuntime()) return invoke('rules_toggle', { id, enabled });
    const found = mockRules.find((r) => r.id === id);
    if (found) found.enabled = enabled;
    notifyMock('settings:changed', 'rule_toggled');
    return mockRevision;
  },

  async deleteRule(id: string): Promise<number> {
    if (isTauriRuntime()) return invoke('rules_delete', { id });
    const idx = mockRules.findIndex((r) => r.id === id);
    if (idx >= 0) mockRules.splice(idx, 1);
    notifyMock('settings:changed', 'rule_deleted');
    return mockRevision;
  },

  async getVaultStatus(): Promise<VaultStatus> {
    if (isTauriRuntime()) return invoke('vault_status');
    return {
      state: 'unlocked',
      mode: 'os_protected',
      generation: 1,
      sqlcipherActive: false,
      error: null,
    };
  },

  async lockVault(): Promise<VaultStatus> {
    if (isTauriRuntime()) return invoke('vault_lock');
    return {
      state: 'locked',
      mode: 'os_protected',
      generation: 2,
      sqlcipherActive: false,
      error: null,
    };
  },

  async unlockVault(passphrase?: string): Promise<VaultStatus> {
    if (isTauriRuntime()) return invoke('vault_unlock', { passphrase: passphrase ?? null });
    return {
      state: 'unlocked',
      mode: 'os_protected',
      generation: 3,
      sqlcipherActive: false,
      error: null,
    };
  },

  async changeVaultProtection(
    targetMode: 'os_protected' | 'passphrase',
    currentPassphrase?: string,
    newPassphrase?: string,
  ): Promise<VaultStatus> {
    if (isTauriRuntime()) {
      return invoke('vault_change_protection', {
        targetMode,
        currentPassphrase: currentPassphrase ?? null,
        newPassphrase: newPassphrase ?? null,
      });
    }
    return {
      state: 'unlocked',
      mode: targetMode,
      generation: 4,
      sqlcipherActive: false,
      error: null,
    };
  },

  async subscribe(
    channel: 'history:changed' | 'monitoring:changed' | 'settings:changed',
    handler: (ev: RevisionEvent) => void,
  ): Promise<UnlistenFn> {
    if (isTauriRuntime()) {
      return listen<RevisionEvent>(channel, (event) => handler(event.payload));
    }
    let set = listeners.get(channel);
    if (!set) {
      set = new Set();
      listeners.set(channel, set);
    }
    set.add(handler);
    return () => {
      set?.delete(handler);
    };
  },
};
