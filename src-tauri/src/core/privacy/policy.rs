//! Capture-gate privacy policy for ClipVault.
//!
//! Evaluates whether a newly detected clipboard event should be stored or
//! silently skipped based on user consent, pause/private state, OS
//! confidential markers, and per-application exclusion rules.

use crate::contracts::dto::PrivacyExclusionDto;
use crate::core::clipboard::models::SourceAppInfo;
use crate::core::settings::models::AppSettings;

/// Result of evaluating the privacy gate before ingesting a clipboard capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDecision {
    /// Capture is permitted to continue to classification and storage.
    Allow,
    /// Skipped because the user has not yet granted capture consent.
    SkipNoConsent,
    /// Skipped because monitoring is paused or private mode is active.
    SkipPausedOrPrivate,
    /// Skipped because the OS flagged the clipboard item as confidential/concealed.
    SkipConfidentialFlag,
    /// Skipped because the originating application matches an enabled exclusion rule.
    SkipExcludedApp,
    /// Skipped because strict exclusion is enabled, exclusions exist, and the source app is unknown.
    SkipUnknownSourceStrict,
}

/// Evaluates whether a clipboard capture should be allowed or skipped.
///
/// Checks are ordered from broadest to most specific:
/// 1. Explicit user consent (`settings.consent_granted`)
/// 2. Temporary pause or private mode
/// 3. OS confidential clipboard flag (when enabled in settings)
/// 4. Per-app exclusions matched case-insensitively on key or display name
/// 5. Strict-mode fallback when the source app cannot be identified
pub fn evaluate_capture_gate(
    settings: &AppSettings,
    paused: bool,
    private_mode: bool,
    is_confidential: bool,
    source_app: Option<&SourceAppInfo>,
    exclusions: &[PrivacyExclusionDto],
) -> GateDecision {
    if !settings.consent_granted {
        return GateDecision::SkipNoConsent;
    }
    if paused || private_mode {
        return GateDecision::SkipPausedOrPrivate;
    }
    if settings.ignore_confidential_clipboard && is_confidential {
        return GateDecision::SkipConfidentialFlag;
    }

    match source_app {
        Some(source) => {
            let key_lower = source.app_key.to_lowercase();
            let name_lower = source.display_name.to_lowercase();
            // Match on either app_key or display_name within the same OS platform.
            let excluded = exclusions.iter().any(|ex| {
                ex.enabled
                    && ex.platform == source.platform
                    && (ex.app_key.to_lowercase() == key_lower
                        || ex.display_name.to_lowercase() == name_lower)
            });
            if excluded {
                return GateDecision::SkipExcludedApp;
            }
        }
        None => {
            // In strict mode, refuse unknown sources whenever at least one exclusion is active
            // so excluded apps cannot leak data when the OS omits foreground window info.
            if settings.strict_exclusion && exclusions.iter().any(|ex| ex.enabled) {
                return GateDecision::SkipUnknownSourceStrict;
            }
        }
    }

    GateDecision::Allow
}
