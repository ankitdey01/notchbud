// Layout regressions in the embedded island.

use std::path::PathBuf;

fn ui_file(name: &str) -> String {
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("ui");
    p.push(name);
    std::fs::read_to_string(&p).unwrap_or_else(|_| panic!("missing ui/{name}"))
}

/// Strip ALL whitespace so selector formatting (`.a> :b` vs `.a > :b`,
/// newlines, indentation) can never fake a pass or a fail.
fn flat(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

fn css() -> String {
    flat(&ui_file("styles.css"))
}

/// True when any rule containing `selector` (standalone or grouped, e.g.
/// `a, b { ... }`) also contains `decl`. A plain substring check fails on
/// grouped selectors, where `{` follows the last selector only.
fn rule_has(css: &str, selector: &str, decl: &str) -> bool {
    let mut from = 0;
    while let Some(i) = css[from..].find(selector) {
        let start = from + i;
        match css[start..].find('}') {
            Some(end) if css[start..start + end].contains(decl) => return true,
            Some(_) => from = start + selector.len(),
            None => return false,
        }
    }
    false
}

/// The visible panel must fill the navbar-to-shell space on short pages.
#[test]
fn overlay_pages_fill_the_visible_panel() {
    let css = css();
    for (page, panel) in [
        ("menu", "#screen-menu.menugrid"),
        ("chats-empty", "#chats-empty"),
        ("chats-list", "#screen-chats#chats-list"),
        ("notifications-empty", "#notif-empty"),
        ("notifications-list", "#screen-notifications#notif-list"),
        ("settings", ".profile-card"),
    ] {
        assert!(
            rule_has(&css, panel, "flex:1;"),
            "{page}: fill missing on the visible panel — \
             the dotted box collapses instead of reaching the edges"
        );
    }
}

/// Chat history must bottom-anchor with margin-top:auto on the first
/// turn — never justify-content:flex-end, which lays overflowing turns
/// out above the box where no scrollbar can reach them (early turns go
/// permanently invisible in long chats while their boxes still overlap
/// the navbar region).
#[test]
fn history_top_stays_reachable() {
    let css = css();
    assert!(
        !rule_has(&css, ".history", "justify-content:flex-end"),
        "history pinned with flex-end — overflowing turns escape above the box, unreachable"
    );
    assert!(
        rule_has(&css, ".history>:first-child", "margin-top:auto;"),
        "history bottom anchor missing — short chats strand at the top"
    );
}

/// The greeting clips with overflow:hidden (single-line ellipsis), so its
/// line-height must clear descenders ("Good Evening" has two g's) on every
/// font — a tight factor cuts glyph tails in WebView2's Segoe UI.
#[test]
fn greeting_line_height_clears_descenders() {
    let css = css();
    assert!(
        rule_has(&css, ".greet-title", "line-height:normal;"),
        "greeting line-height too tight — descenders clip under overflow:hidden"
    );
}

/// The confirm-page chat name is single-line ellipsis gray text, so its
/// line-height needs the same descender headroom as the greeting — a
/// WebView2/Segoe `normal` box clips tails like the g in
/// "Brief Greeting Interaction" under overflow:hidden.
#[test]
fn confirm_name_line_height_clears_descenders() {
    let css = css();
    assert!(
        rule_has(&css, ".confirm-name", "line-height:1.4;"),
        "confirm name line-height too tight — title tails clip under overflow:hidden"
    );
}

#[test]
fn chat_bubbles_hug_their_text_and_align_by_role() {
    let css = css();
    for (selector, alignment) in [
        (".turn-user{", "align-self:flex-end;"),
        (".turn-assistant{", "align-self:flex-start;"),
    ] {
        assert!(rule_has(&css, selector, alignment), "{selector}");
        assert!(rule_has(&css, selector, "width:fit-content;"), "{selector}");
        assert!(rule_has(&css, selector, "max-width:"), "{selector}");
    }
}
