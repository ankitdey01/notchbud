// notchbud library crate: motion math (state) + shell renderer (render) +
// WebView2 island content (island_web) + the Groq connector (connector)
// + greeting helpers (user) + local chat sessions (sessions). Window shell
// (main.rs), tray and prefs live in the binary crate.
pub mod connector;
pub mod island_web;
pub mod render;
pub mod sessions;
pub mod shot;
pub mod state;
pub mod updater;
pub mod user;

/// Local profile dir: %APPDATA%\notchbud by default. Tests point
/// NOTCHBUD_DATA_DIR at a temp dir so they never touch the real profile.
pub fn data_dir() -> Option<std::path::PathBuf> {
    if let Some(dir) = std::env::var_os("NOTCHBUD_DATA_DIR") {
        if !dir.is_empty() {
            return Some(std::path::PathBuf::from(dir));
        }
    }
    std::env::var_os("APPDATA").map(|base| std::path::Path::new(&base).join("notchbud"))
}

/// Replace a profile file only after writing the complete new value next to it.
pub fn write_profile_file(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    std::fs::create_dir_all(path.parent().ok_or("mkdir")?).map_err(|_| "mkdir")?;
    // The single-instance mutex is session-local. Each writer owns its staging file.
    let tmp = path.with_added_extension(format!("{}.tmp", sessions::new_id()));
    let mut file = std::fs::File::create_new(&tmp).map_err(|_| "write")?;
    let written = file.write_all(bytes).map_err(|_| "write");
    drop(file);
    let result = written.and_then(|_| std::fs::rename(&tmp, path).map_err(|_| "rename"));
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result.map_err(String::from)
}
