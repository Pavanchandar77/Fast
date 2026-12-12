//! Notes and recent downloads on the island. Notes stay in the Nexus data
//! directory. Downloads are only listed, then opened with the existing file tool.

use std::path::{Path, PathBuf};

use nx_power::{NoteColor, NotesStore};

pub fn notes_path() -> PathBuf {
    nx_assistant::audit::data_dir().join("notes.json")
}

pub fn downloads_dir() -> PathBuf {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_default();
    PathBuf::from(home).join("Downloads")
}

pub fn load_notes_from(path: &Path) -> NotesStore {
    let Ok(text) = std::fs::read_to_string(path) else {
        return NotesStore::new();
    };
    serde_json::from_str(&text).unwrap_or_else(|_| NotesStore::new())
}

pub fn save_notes_to(path: &Path, store: &NotesStore) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

pub fn add_note_at(path: &Path, text: &str, now_ms: u64) -> Result<(), String> {
    let text = text.trim();
    if text.is_empty() {
        return Err("Type note and then the text.".into());
    }
    let mut store = load_notes_from(path);
    let title: String = text.chars().take(42).collect();
    store.create_note(title, text, Vec::new(), NoteColor::Yellow, now_ms);
    save_notes_to(path, &store)
}

pub fn note_lines(store: &NotesStore, limit: usize) -> Vec<String> {
    store
        .search("")
        .into_iter()
        .take(limit)
        .map(|note| {
            let body = if note.title.is_empty() {
                note.content.as_str()
            } else {
                note.title.as_str()
            };
            body.chars().take(42).collect()
        })
        .collect()
}

pub fn recent_notes(limit: usize) -> Vec<String> {
    note_lines(&load_notes_from(&notes_path()), limit)
}

pub fn add_note(text: &str) -> Result<(), String> {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    add_note_at(&notes_path(), text, now_ms)
}

/// Newest files in `dir`, skipping directories. Missing folders are empty.
pub fn recent_files(dir: &Path, limit: usize) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<(u64, PathBuf)> = read
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().map(|kind| kind.is_file()).unwrap_or(false))
        .filter_map(|entry| {
            let modified = entry
                .metadata()
                .ok()
                .and_then(|meta| meta.modified().ok())
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|dur| dur.as_secs())
                .unwrap_or(0);
            Some((modified, entry.path()))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.into_iter().take(limit).map(|(_, path)| path).collect()
}

pub fn recent_downloads(limit: usize) -> Vec<PathBuf> {
    recent_files(&downloads_dir(), limit)
}

/// `note buy milk` saves the rest. The prefix is case-insensitive.
pub fn note_body(prompt: &str) -> Option<&str> {
    let trimmed = prompt.trim();
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower.strip_prefix("note ")?;
    let body = &trimmed[trimmed.len() - rest.len()..];
    Some(body.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_prefix_and_roundtrip_stay_in_the_temp_dir() {
        assert_eq!(note_body("note buy milk"), Some("buy milk"));
        assert_eq!(note_body("NOTE  eggs"), Some("eggs"));
        assert!(note_body("notebook").is_none());
        let path = std::env::temp_dir().join("nexus-notes-test.json");
        let _ = std::fs::remove_file(&path);
        add_note_at(&path, "buy milk", 10).unwrap();
        add_note_at(&path, "call home", 20).unwrap();
        let lines = note_lines(&load_notes_from(&path), 2);
        assert_eq!(lines[0], "call home");
        assert!(lines.iter().any(|line| line.contains("milk")));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn recent_files_are_newest_first_and_skip_directories() {
        let dir = std::env::temp_dir().join("nexus-downloads-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("old.txt"), "a").unwrap();
        std::fs::create_dir(dir.join("folder")).unwrap();
        std::fs::write(dir.join("new.txt"), "b").unwrap();
        let stamp = |name: &str, secs: u64| {
            let file = std::fs::OpenOptions::new()
                .write(true)
                .open(dir.join(name))
                .unwrap();
            file.set_modified(
                std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs),
            )
            .unwrap();
        };
        stamp("old.txt", 10);
        stamp("new.txt", 50);
        let files = recent_files(&dir, 4);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].file_name().unwrap(), "new.txt");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
