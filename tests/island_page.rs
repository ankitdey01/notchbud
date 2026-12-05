// Contracts across the embedded page, its script, and the native host.

use std::path::PathBuf;

fn ui_file(name: &str) -> String {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("ui");
    p.push(name);
    std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("missing ui/{name}"))
}

fn src_file(name: &str) -> String {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("src");
    p.push(name);
    std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("missing src/{name}"))
}

fn js() -> String {
    ui_file("app.js")
}

fn html() -> String {
    ui_file("index.html")
}

/// Every element id the script looks up must exist in the page, or the lookup
/// is a silent null and that whole flow (key entry, send, settings) is dead.
#[test]
fn js_element_ids_exist_in_html() {
    let js = js();
    let html = html();
    let mut ids: Vec<String> = Vec::new();
    let mut rest = js.as_str();
    while let Some(i) = rest.find("el(\"") {
        let after = &rest[i + 4..];
        if let Some(end) = after.find('"') {
            ids.push(after[..end].to_owned());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    assert!(!ids.is_empty(), "no el() lookups found — scanner broke");
    for id in &ids {
        assert!(
            html.contains(&format!("id=\"{id}\"")),
            "ui/app.js looks up #{id}, but ui/index.html has no such id"
        );
    }
}

#[test]
fn custom_provider_has_accessible_stepped_flow() {
    let h = html();
    for field in ["custom-base-url", "custom-api-key", "custom-model"] {
        assert!(
            h.contains(&format!("for=\"{field}\"")),
            "{field} needs a visible label"
        );
    }
    assert!(
        h.contains("<progress"),
        "step position must be programmatically available"
    );
    assert!(
        h.contains("role=\"combobox\"") && h.contains("role=\"listbox\""),
        "model picker must expose the combobox/listbox pattern"
    );
}

/// No external navigation inside the embedded page: one click on a raw
/// `http` link navigates the WebView away from the island page and every
/// Rust push/intent silently no-ops until restart. External URLs must go
/// through Rust (system browser), never an anchor.
#[test]
fn island_html_has_no_external_links() {
    assert!(
        !html().contains("href=\"http"),
        "embedded page must not link out: open external URLs via Rust"
    );
}

/// `type: "xxx"` values the page can post.
fn posted_intents(source: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = source;
    while let Some(i) = rest.find("type: \"") {
        let after = &rest[i + 7..];
        if let Some(end) = after.find('"') {
            out.push(after[..end].to_owned());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Every intent the page posts must have a Rust handler arm, or the click
/// silently does nothing.
#[test]
fn posted_intents_have_rust_handlers() {
    let posted = posted_intents(&js());
    assert!(!posted.is_empty(), "no intents found — scanner broke");
    let main = src_file("main.rs");
    let span = main
        .find("fn handle_webmsg")
        .and_then(|s| main[s..].find("\nfn ").map(|e| main[s..s + e].to_string()))
        .expect("handle_webmsg not found");
    for intent in &posted {
        assert!(
            span.contains(&format!("Some(\"{intent}\")")),
            "page posts {intent:?}, but handle_webmsg has no arm for it"
        );
    }
}
