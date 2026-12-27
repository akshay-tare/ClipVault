use crate::contracts::dto::FormatKind;

#[derive(Debug, Clone)]
pub struct SourceAppInfo {
    pub platform: String,
    pub app_key: String,
    pub display_name: String,
}

#[derive(Debug, Clone)]
pub enum CapturedPayload {
    Text(String),
    ImagePng {
        bytes: Vec<u8>,
        width: u32,
        height: u32,
    },
    FileReferences(Vec<String>),
}

#[derive(Debug, Clone)]
pub struct CaptureCandidate {
    pub payload: CapturedPayload,
    pub source_app: Option<SourceAppInfo>,
    pub is_confidential: bool,
}

#[derive(Debug, Clone)]
pub struct ClassifiedCapture {
    pub format_kind: FormatKind,
    pub title: String,
    pub preview_text: String,
    pub mime_type: String,
    pub payload_hash: String,
    pub size_bytes: i64,
    pub char_count: i64,
    pub is_sensitive: bool,
    pub text_value: Option<String>,
    pub image_bytes: Option<Vec<u8>>,
    pub image_width: Option<i64>,
    pub image_height: Option<i64>,
}
