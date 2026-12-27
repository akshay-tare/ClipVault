//! Data Transfer Objects (DTOs) exchanged between ClipVault's Rust backend and WebView UI.
//!
//! Every type here derives `serde::Serialize` and `serde::Deserialize` using
//! `camelCase` field names (and `snake_case` enum variants) to match the
//! TypeScript frontend contract.

use serde::{Deserialize, Serialize};

/// Semantic category assigned to a captured clipboard item.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FormatKind {
    Text,
    Code,
    Url,
    Email,
    Image,
    FileRef,
    Unsupported,
}

impl FormatKind {
    /// Returns the canonical lowercase string stored in SQLite for this format kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Code => "code",
            Self::Url => "url",
            Self::Email => "email",
            Self::Image => "image",
            Self::FileRef => "file_ref",
            Self::Unsupported => "unsupported",
        }
    }

    /// Parses a stored database string back into a [`FormatKind`], defaulting unknown values to `Unsupported`.
    pub fn parse(value: &str) -> Self {
        match value {
            "text" => Self::Text,
            "code" => Self::Code,
            "url" => Self::Url,
            "email" => Self::Email,
            "image" => Self::Image,
            "file_ref" => Self::FileRef,
            _ => Self::Unsupported,
        }
    }
}

/// Ordering options for history and search result pages.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SortBy {
    #[default]
    Newest,
    Oldest,
    LastUsed,
    MostUsed,
}

/// Query matching strategy for clipboard history search.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SearchMode {
    #[default]
    Literal,
    Regex,
}

/// High-level state of the background clipboard monitor shown in the UI.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MonitoringStateKind {
    Idle,
    Active,
    Paused,
    Private,
    Degraded,
    StorageError,
    Stopping,
}

/// Support level for an individual OS integration capability.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityStatus {
    Supported,
    Degraded,
    Unavailable,
    PermissionRequired,
}

/// Lightweight clipboard item metadata used in virtualized history and Quick Paste lists.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardItemSummaryDto {
    pub id: String,
    pub format_kind: FormatKind,
    pub title: String,
    pub preview_text: String,
    pub size_bytes: i64,
    pub char_count: i64,
    pub captured_at: i64,
    pub last_copied_at: i64,
    pub last_used_at: Option<i64>,
    pub copy_count: i64,
    pub use_count: i64,
    pub source_app: Option<String>,
    pub is_pinned: bool,
    pub is_favorite: bool,
    pub is_sensitive: bool,
    pub deleted_at: Option<i64>,
}

/// Full clipboard item payload returned when inspecting or previewing a selected item.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardItemDetailDto {
    pub summary: ClipboardItemSummaryDto,
    pub text_content: Option<String>,
    pub mime_type: String,
    pub image_data_url: Option<String>,
    pub image_width: Option<i64>,
    pub image_height: Option<i64>,
    pub file_paths: Vec<String>,
}

/// Optional filter and pagination parameters for listing or searching clipboard history.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HistoryFilterDto {
    pub pinned_only: Option<bool>,
    pub favorites_only: Option<bool>,
    pub format_kinds: Option<Vec<FormatKind>>,
    pub source_app: Option<String>,
    pub collection_id: Option<String>,
    pub since_ms: Option<i64>,
    pub until_ms: Option<i64>,
    pub sort_by: Option<SortBy>,
    pub cursor: Option<String>,
    pub limit: Option<usize>,
}

/// A single cursor-paginated slice of clipboard history items.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPageDto {
    pub items: Vec<ClipboardItemSummaryDto>,
    pub next_cursor: Option<String>,
    pub total_count: i64,
    pub revision: u64,
}

/// Input payload for literal or regular-expression search across clipboard history.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequestDto {
    pub query: String,
    pub mode: SearchMode,
    pub case_sensitive: bool,
    pub filters: HistoryFilterDto,
    pub request_id: Option<String>,
}

/// Search response wrapping matched items alongside timing and truncation metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultDto {
    pub page: HistoryPageDto,
    pub request_id: Option<String>,
    pub elapsed_ms: u64,
    pub truncated_scan: bool,
}

/// Result of pre-validating a user-supplied regex pattern before searching.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegexValidationDto {
    pub valid: bool,
    pub error: Option<String>,
}

/// Controls whether pasting preserves rich formatting or strips down to plain text.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PasteMode {
    Normal,
    PlainText,
}

/// Outcome classification returned after attempting to paste an item into a target app.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PasteOutcomeKind {
    PasteDispatched,
    CopiedFallback,
    Denied,
    Failed,
}

/// Result payload describing what happened when the user invoked paste.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasteResultDto {
    pub outcome: PasteOutcomeKind,
    pub message: String,
    pub revision: u64,
}

/// Snapshot of clipboard monitoring flags, skip counter, and current store revision.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitoringStatusDto {
    pub state: MonitoringStateKind,
    pub consent_granted: bool,
    pub paused: bool,
    pub private_mode: bool,
    pub skipped_count: u64,
    pub reason: Option<String>,
    pub revision: u64,
}

/// Per-application privacy exclusion rule that prevents capturing from sensitive apps.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivacyExclusionDto {
    pub id: i64,
    pub platform: String,
    pub app_key: String,
    pub display_name: String,
    pub enabled: bool,
}

/// User-configurable application preferences persisted in SQLite.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettingsDto {
    pub consent_granted: bool,
    pub theme: String,
    pub density: String,
    pub reduced_motion: bool,
    pub launch_at_login: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub capture_text: bool,
    pub capture_images: bool,
    pub capture_files: bool,
    pub keep_duplicates: bool,
    pub skip_likely_credentials: bool,
    pub ignore_confidential_clipboard: bool,
    pub strict_exclusion: bool,
    pub retention_days: u32,
    pub max_items: u32,
    pub quota_mb: u32,
    pub max_text_bytes: u32,
    pub max_image_bytes: u32,
    pub trash_expiry_days: u32,
    pub shortcut_quick_paste: String,
    pub shortcut_history: String,
    pub shortcut_pin_current: String,
    pub shortcut_toggle_monitoring: String,
    pub revision: u64,
}

/// Registration result for a single global keyboard shortcut binding.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutStatusDto {
    pub action: String,
    pub binding: String,
    pub registered: bool,
    pub error: Option<String>,
}

/// Disk and item-count usage breakdown for the ClipVault data directory.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageUsageDto {
    pub total_bytes: u64,
    pub database_bytes: u64,
    pub attachments_bytes: u64,
    pub active_items: i64,
    pub pinned_items: i64,
    pub favorite_items: i64,
    pub trashed_items: i64,
    pub quota_bytes: u64,
}

/// Status and explanatory note for a single platform capability.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityInfoDto {
    pub status: CapabilityStatus,
    pub note: String,
}

/// Aggregate report of OS integration capabilities exposed to the settings UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformCapabilitiesDto {
    pub os: String,
    pub session: String,
    pub capture: CapabilityInfoDto,
    pub source_app: CapabilityInfoDto,
    pub global_shortcuts: CapabilityInfoDto,
    pub focus_recovery: CapabilityInfoDto,
    pub auto_paste: CapabilityInfoDto,
}

/// Metadata preview returned when inspecting a backup archive before restoring it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummaryDto {
    pub format_version: u32,
    pub schema_version: u32,
    pub created_at: i64,
    pub item_count: usize,
    pub pinned_count: usize,
    pub includes_settings: bool,
    pub encrypted: bool,
}

/// Counts reported after restoring items from a backup archive.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRestoreResultDto {
    pub restored_items: usize,
    pub skipped_duplicates: usize,
    pub revision: u64,
}

/// User-created folder/collection used to organize clipboard items.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CollectionDto {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub item_count: i64,
    pub created_at: i64,
}

/// Reusable text template snippet with optional placeholder variables and tags.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnippetDto {
    pub id: String,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub variables: Vec<String>,
    pub is_pinned: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Lifecycle state machine values for the encrypted local vault.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VaultStateKind {
    Uninitialized,
    Locked,
    Unlocking,
    Unlocked,
    Locking,
    Maintenance,
    ErrorLocked,
}

/// Current vault lock status, protection mode, transition generation, and error info.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatusDto {
    pub state: VaultStateKind,
    pub mode: Option<String>,
    pub generation: u64,
    pub sqlcipher_active: bool,
    pub error: Option<String>,
}

/// Item count grouped by [`FormatKind`] for usage analytics.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeStatDto {
    pub format_kind: FormatKind,
    pub count: i64,
}

/// Item count grouped by source application display name for usage analytics.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceAppStatDto {
    pub app_name: String,
    pub count: i64,
}

/// Capture count for a single calendar day in the activity timeline chart.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyActivityDto {
    pub day_label: String,
    pub day_offset: i64,
    pub count: i64,
}

/// Aggregate clipboard usage statistics displayed on the analytics view.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStatsDto {
    pub total_items: i64,
    pub pinned_items: i64,
    pub favorite_items: i64,
    pub sensitive_items: i64,
    pub total_copies: i64,
    pub total_uses: i64,
    pub storage_bytes: u64,
    pub captured_today: i64,
    pub captured_last_7_days: i64,
    pub captured_last_30_days: i64,
    pub by_type: Vec<TypeStatDto>,
    pub top_apps: Vec<SourceAppStatDto>,
    pub daily_activity: Vec<DailyActivityDto>,
}

/// Persisted automation rule that matches newly captured items and applies actions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationRuleDto {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub match_format_kind: Option<String>,
    pub match_source_app: Option<String>,
    pub match_pattern: Option<String>,
    pub match_is_regex: bool,
    pub action_skip: bool,
    pub action_pin: bool,
    pub action_favorite: bool,
    pub action_tag: Option<String>,
    pub action_transform: Option<String>,
    pub priority: i64,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Input payload for creating or updating an [`AutomationRuleDto`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutomationRuleInputDto {
    pub id: Option<String>,
    pub name: String,
    pub enabled: bool,
    pub match_format_kind: Option<String>,
    pub match_source_app: Option<String>,
    pub match_pattern: Option<String>,
    pub match_is_regex: bool,
    pub action_skip: bool,
    pub action_pin: bool,
    pub action_favorite: bool,
    pub action_tag: Option<String>,
    pub action_transform: Option<String>,
    pub priority: i64,
}
