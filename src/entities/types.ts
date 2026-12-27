/**
 * @file Shared TypeScript domain types and IPC payload interfaces mirrored from the Tauri Rust backend.
 */

/** Detected content category for a captured clipboard item. */
export type FormatKind = 'text' | 'code' | 'url' | 'email' | 'image' | 'file_ref' | 'unsupported';
/** Sort order options for clipboard history and trash queries. */
export type SortBy = 'newest' | 'oldest' | 'last_used' | 'most_used';
/** Search matching strategy: plain substring (`literal`) or regular expression (`regex`). */
export type SearchMode = 'literal' | 'regex';
/** Current lifecycle state of the background clipboard monitor. */
export type MonitoringStateKind =
  | 'idle'
  | 'active'
  | 'paused'
  | 'private'
  | 'degraded'
  | 'storage_error'
  | 'stopping';
/** Support level reported for each OS-dependent desktop capability. */
export type CapabilityStatus = 'supported' | 'degraded' | 'unavailable' | 'permission_required';
/** Whether pasting preserves original formatting or strips it to plain text. */
export type PasteMode = 'normal' | 'plain_text';
/** Result status returned after attempting to copy or auto-paste a clipboard item. */
export type PasteOutcomeKind = 'paste_dispatched' | 'copied_fallback' | 'denied' | 'failed';

/** Lightweight metadata record rendered in history lists and search results. */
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

/** Full clipboard item payload fetched on demand for the preview inspector. */
export interface ClipboardItemDetail {
  summary: ClipboardItemSummary;
  textContent: string | null;
  mimeType: string;
  imageDataUrl: string | null;
  imageWidth: number | null;
  imageHeight: number | null;
  filePaths: string[];
}

/** Filter and pagination parameters for listing history or trash entries. */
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

/** Paginated list response paired with the backend revision counter. */
export interface HistoryPage {
  items: ClipboardItemSummary[];
  nextCursor: string | null;
  totalCount: number;
  revision: number;
}

/** Request payload for literal or regex clipboard history searches. */
export interface SearchRequest {
  query: string;
  mode: SearchMode;
  caseSensitive: boolean;
  filters: HistoryFilter;
  requestId?: string;
}

/** Search response including matching page, timing info, and truncation status. */
export interface SearchResult {
  page: HistoryPage;
  requestId: string | null;
  elapsedMs: number;
  truncatedScan: boolean;
}

/** Result of checking whether a user-supplied regex pattern compiles safely. */
export interface RegexValidation {
  valid: boolean;
  error: string | null;
}

/** Outcome returned by copy and paste IPC commands. */
export interface PasteResult {
  outcome: PasteOutcomeKind;
  message: string;
  revision: number;
}

/** Live snapshot of clipboard monitoring state and privacy flags. */
export interface MonitoringStatus {
  state: MonitoringStateKind;
  consentGranted: boolean;
  paused: boolean;
  privateMode: boolean;
  skippedCount: number;
  reason: string | null;
  revision: number;
}

/** Application rule preventing clipboard captures from a specific source app. */
export interface PrivacyExclusion {
  id: number;
  platform: string;
  appKey: string;
  displayName: string;
  enabled: boolean;
}

/** Persisted user preferences covering appearance, capture, retention, and shortcuts. */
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

/** Registration status for a single global keyboard shortcut action. */
export interface ShortcutStatus {
  action: string;
  binding: string;
  registered: boolean;
  error: string | null;
}

/** Disk usage and item counts across the local database and encrypted attachments. */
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

/** Availability status and explanation for a single platform integration feature. */
export interface CapabilityInfo {
  status: CapabilityStatus;
  note: string;
}

/** Summary of desktop runtime capabilities exposed to the About screen. */
export interface PlatformCapabilities {
  os: string;
  session: string;
  capture: CapabilityInfo;
  sourceApp: CapabilityInfo;
  globalShortcuts: CapabilityInfo;
  focusRecovery: CapabilityInfo;
  autoPaste: CapabilityInfo;
}

/** Metadata describing an encrypted `.cvbak.age` backup archive. */
export interface BackupSummary {
  formatVersion: number;
  schemaVersion: number;
  createdAt: number;
  itemCount: number;
  pinnedCount: number;
  includesSettings: boolean;
  encrypted: boolean;
}

/** Result counts returned after restoring items from a backup archive. */
export interface BackupRestoreResult {
  restoredItems: number;
  skippedDuplicates: number;
  revision: number;
}

/** Event payload emitted over Tauri IPC channels when backend state changes. */
export interface RevisionEvent {
  revision: number;
  reason: string;
}

/** User-created folder/collection used to organize clipboard entries. */
export interface CollectionItem {
  id: string;
  name: string;
  color: string | null;
  itemCount: number;
  createdAt: number;
}

/** Reusable text template supporting `{{variable}}` placeholder substitution. */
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

/** Built-in non-destructive text transformation actions. */
export type TransformKind =
  | 'trim'
  | 'uppercase'
  | 'lowercase'
  | 'title_case'
  | 'json_pretty'
  | 'json_minify'
  | 'url_clean'
  | 'collapse_whitespace';

/** Current lock state, key-protection mode, and encryption status of the local vault. */
export interface VaultStatus {
  state: 'uninitialized' | 'locked' | 'unlocking' | 'unlocked' | 'locking' | 'maintenance' | 'error_locked';
  mode: string | null;
  generation: number;
  sqlcipherActive: boolean;
  error: string | null;
}

/** Item count grouped by clipboard `FormatKind`. */
export interface TypeStat {
  formatKind: FormatKind;
  count: number;
}

/** Item count grouped by originating desktop application name. */
export interface SourceAppStat {
  appName: string;
  count: number;
}

/** Daily capture count bucket for the 14-day activity bar chart. */
export interface DailyActivity {
  dayLabel: string;
  dayOffset: number;
  count: number;
}

/** Aggregated offline usage statistics computed from the local database. */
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

/** Persisted automation rule evaluated locally against new clipboard captures. */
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

/** Input payload for creating or updating an automation rule. */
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
