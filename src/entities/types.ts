export type FormatKind = 'text' | 'code' | 'url' | 'email' | 'image' | 'file_ref' | 'unsupported';
export type SortBy = 'newest' | 'oldest' | 'last_used' | 'most_used';
export type SearchMode = 'literal' | 'regex';
export type MonitoringStateKind =
  | 'idle'
  | 'active'
  | 'paused'
  | 'private'
  | 'degraded'
  | 'storage_error'
  | 'stopping';
export type CapabilityStatus = 'supported' | 'degraded' | 'unavailable' | 'permission_required';
export type PasteMode = 'normal' | 'plain_text';
export type PasteOutcomeKind = 'paste_dispatched' | 'copied_fallback' | 'denied' | 'failed';

export interface ClipboardItemSummary {
  id: string;
  formatKind: FormatKind;
  title: string;
  previewText: string;
  sizeBytes: number;
  charCount: number;
  capturedAt: number;
  lastCopiedAt: number;
  lastUsedAt: number | null;
  copyCount: number;
  useCount: number;
  sourceApp: string | null;
  isPinned: boolean;
  isFavorite: boolean;
  isSensitive: boolean;
  deletedAt: number | null;
}

export interface ClipboardItemDetail {
  summary: ClipboardItemSummary;
  textContent: string | null;
  mimeType: string;
  imageDataUrl: string | null;
  imageWidth: number | null;
  imageHeight: number | null;
  filePaths: string[];
}

export interface HistoryFilter {
  pinnedOnly?: boolean;
  favoritesOnly?: boolean;
  formatKinds?: FormatKind[];
  sourceApp?: string;
  collectionId?: string;
  sinceMs?: number;
  untilMs?: number;
  sortBy?: SortBy;
  cursor?: string;
  limit?: number;
}

export interface HistoryPage {
  items: ClipboardItemSummary[];
  nextCursor: string | null;
  totalCount: number;
  revision: number;
}

export interface SearchRequest {
  query: string;
  mode: SearchMode;
  caseSensitive: boolean;
  filters: HistoryFilter;
  requestId?: string;
}

export interface SearchResult {
  page: HistoryPage;
  requestId: string | null;
  elapsedMs: number;
  truncatedScan: boolean;
}

export interface RegexValidation {
  valid: boolean;
  error: string | null;
}

export interface PasteResult {
  outcome: PasteOutcomeKind;
  message: string;
  revision: number;
}

export interface MonitoringStatus {
  state: MonitoringStateKind;
  consentGranted: boolean;
  paused: boolean;
  privateMode: boolean;
  skippedCount: number;
  reason: string | null;
  revision: number;
}

export interface PrivacyExclusion {
  id: number;
  platform: string;
  appKey: string;
  displayName: string;
  enabled: boolean;
}

export interface AppSettings {
  consentGranted: boolean;
  theme: 'dark' | 'light' | 'system';
  density: 'compact' | 'comfortable';
  reducedMotion: boolean;
  launchAtLogin: boolean;
  startMinimized: boolean;
  closeToTray: boolean;
  captureText: boolean;
  captureImages: boolean;
  captureFiles: boolean;
  keepDuplicates: boolean;
  skipLikelyCredentials: boolean;
  ignoreConfidentialClipboard: boolean;
  strictExclusion: boolean;
  retentionDays: number;
  maxItems: number;
  quotaMb: number;
  maxTextBytes: number;
  maxImageBytes: number;
  trashExpiryDays: number;
  shortcutQuickPaste: string;
  shortcutHistory: string;
  shortcutPinCurrent: string;
  shortcutToggleMonitoring: string;
  revision: number;
}

export interface ShortcutStatus {
  action: string;
  binding: string;
  registered: boolean;
  error: string | null;
}

export interface StorageUsage {
  totalBytes: number;
  databaseBytes: number;
  attachmentsBytes: number;
  activeItems: number;
  pinnedItems: number;
  favoriteItems: number;
  trashedItems: number;
  quotaBytes: number;
}

export interface CapabilityInfo {
  status: CapabilityStatus;
  note: string;
}

export interface PlatformCapabilities {
  os: string;
  session: string;
  capture: CapabilityInfo;
  sourceApp: CapabilityInfo;
  globalShortcuts: CapabilityInfo;
  focusRecovery: CapabilityInfo;
  autoPaste: CapabilityInfo;
}

export interface BackupSummary {
  formatVersion: number;
  schemaVersion: number;
  createdAt: number;
  itemCount: number;
  pinnedCount: number;
  includesSettings: boolean;
  encrypted: boolean;
}

export interface BackupRestoreResult {
  restoredItems: number;
  skippedDuplicates: number;
  revision: number;
}

export interface RevisionEvent {
  revision: number;
  reason: string;
}

export interface CollectionItem {
  id: string;
  name: string;
  color: string | null;
  itemCount: number;
  createdAt: number;
}

export interface SnippetItem {
  id: string;
  title: string;
  body: string;
  tags: string[];
  variables: string[];
  isPinned: boolean;
  createdAt: number;
  updatedAt: number;
}

export type TransformKind =
  | 'trim'
  | 'uppercase'
  | 'lowercase'
  | 'title_case'
  | 'json_pretty'
  | 'json_minify'
  | 'url_clean'
  | 'collapse_whitespace';

export interface VaultStatus {
  state: 'uninitialized' | 'locked' | 'unlocking' | 'unlocked' | 'locking' | 'maintenance' | 'error_locked';
  mode: string | null;
  generation: number;
  sqlcipherActive: boolean;
  error: string | null;
}

export interface TypeStat {
  formatKind: FormatKind;
  count: number;
}

export interface SourceAppStat {
  appName: string;
  count: number;
}

export interface DailyActivity {
  dayLabel: string;
  dayOffset: number;
  count: number;
}

export interface UsageStats {
  totalItems: number;
  pinnedItems: number;
  favoriteItems: number;
  sensitiveItems: number;
  totalCopies: number;
  totalUses: number;
  storageBytes: number;
  capturedToday: number;
  capturedLast7Days: number;
  capturedLast30Days: number;
  byType: TypeStat[];
  topApps: SourceAppStat[];
  dailyActivity: DailyActivity[];
}

export interface AutomationRule {
  id: string;
  name: string;
  enabled: boolean;
  matchFormatKind: string | null;
  matchSourceApp: string | null;
  matchPattern: string | null;
  matchIsRegex: boolean;
  actionSkip: boolean;
  actionPin: boolean;
  actionFavorite: boolean;
  actionTag: string | null;
  actionTransform: TransformKind | null;
  priority: number;
  createdAt: number;
  updatedAt: number;
}

export interface AutomationRuleInput {
  id?: string | null;
  name: string;
  enabled: boolean;
  matchFormatKind?: string | null;
  matchSourceApp?: string | null;
  matchPattern?: string | null;
  matchIsRegex: boolean;
  actionSkip: boolean;
  actionPin: boolean;
  actionFavorite: boolean;
  actionTag?: string | null;
  actionTransform?: TransformKind | null;
  priority: number;
}
