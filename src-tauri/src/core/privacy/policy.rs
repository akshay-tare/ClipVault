use crate::contracts::dto::PrivacyExclusionDto;
use crate::core::clipboard::models::SourceAppInfo;
use crate::core::settings::models::AppSettings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDecision {
    Allow,
    SkipNoConsent,
    SkipPausedOrPrivate,
    SkipConfidentialFlag,
    SkipExcludedApp,
    SkipUnknownSourceStrict,
}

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
            if settings.strict_exclusion && exclusions.iter().any(|ex| ex.enabled) {
                return GateDecision::SkipUnknownSourceStrict;
            }
        }
    }

    GateDecision::Allow
}
