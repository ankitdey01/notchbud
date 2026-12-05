// Chat history, credential redaction, and Win32 coordinate math.
// No window, no network, no registry: safe on any dev machine.
// Content editing/selection now lives in the WebView2 page; Rust keeps
// the API key, history, the live stream and status lines.

use notchbud::connector::auth::ApiKey;
use notchbud::connector::chat::Role;
use notchbud::state::{client_pt, Chat};
use windows::Win32::Foundation::LPARAM;

// --- history cap: newest 8 turns survive ---

#[test]
fn push_history_caps_at_eight() {
    let mut c = Chat::new();
    for i in 0..10 {
        c.push_history(Role::User, format!("m{i}"));
    }
    assert_eq!(c.history.len(), 8, "HISTORY_MAX must hold");
    assert_eq!(c.history[0].1, "m2", "oldest two turns evicted");
    assert_eq!(c.history[7].1, "m9");
}

#[test]
fn custom_ui_state_exposes_config_but_never_key() {
    let mut c = Chat::new();
    c.tokens = Some(ApiKey::custom("https://example.com/v1", "secret-key", "model-x").unwrap());
    c.catalog_models = vec!["model-x".into(), "model-y".into()];
    c.catalog_status = Some("Choose a model or enter another ID.".into());
    let v = c.ui_state("Hi");
    assert_eq!(v["provider"], "custom");
    assert_eq!(v["baseUrl"], "https://example.com/v1");
    assert_eq!(v["customModel"], "model-x");
    assert_eq!(v["customModels"][1], "model-y");
    assert_eq!(
        v["customCatalogStatus"],
        "Choose a model or enter another ID."
    );
    assert!(!v.to_string().contains("secret-key"));
}

// --- LPARAM packing: low word x, high word y, both signed 16-bit ---

fn pack(x: i32, y: i32) -> LPARAM {
    LPARAM((((y as u32) << 16) | (x as u32 & 0xFFFF)) as isize)
}

#[test]
fn client_pt_sign_extends() {
    let p = client_pt(pack(1, 2));
    assert_eq!((p.x, p.y), (1, 2));
    let p = client_pt(pack(-1, -2));
    assert_eq!((p.x, p.y), (-1, -2));
    let p = client_pt(pack(32767, -32768));
    assert_eq!((p.x, p.y), (32767, -32768));
}
