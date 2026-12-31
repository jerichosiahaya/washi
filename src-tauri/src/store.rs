//! The saved note: one small JSON file, written safely.

use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    /// Other windows can cover the note.
    #[default]
    Normal,
    /// The note floats over other windows.
    Top,
}

/// Where the note sits, in real screen pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub layer: Layer,
    #[serde(default)]
    pub position: Option<Position>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    pub version: u32,
    pub notes: Vec<Note>,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            version: 1,
            notes: vec![Note {
                id: "n1".into(),
                title: String::new(),
                text: String::new(),
                layer: Layer::Normal,
                position: None,
            }],
        }
    }
}

/// Reads the saved file. A missing file gives a fresh note. A damaged file is
/// kept under another name, so nothing written is lost.
pub fn load(path: &Path) -> io::Result<Book> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Book::default()),
        Err(e) => return Err(e),
    };
    match serde_json::from_slice::<Book>(&bytes) {
        Ok(book) if book.version == 1 && !book.notes.is_empty() => Ok(book),
        _ => {
            fs::rename(path, damaged_name(path))?;
            Ok(Book::default())
        }
    }
}

/// Writes a temporary file first, then swaps it in, so a crash halfway
/// through leaves the old file whole.
pub fn save(path: &Path, book: &Book) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("json.tmp");
    let mut file = fs::File::create(&temp)?;
    file.write_all(&serde_json::to_vec_pretty(book)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temp, path)
}

fn damaged_name(path: &Path) -> PathBuf {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    path.with_file_name(format!("notes.damaged-{seconds}.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("washi-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn missing_file_gives_one_unpinned_note() {
        let book = load(&folder("missing").join("notes.json")).unwrap();
        assert_eq!(book.notes.len(), 1);
        assert_eq!(book.notes[0].layer, Layer::Normal);
    }

    #[test]
    fn saved_note_comes_back_the_same() {
        let path = folder("roundtrip").join("notes.json");
        let mut book = Book::default();
        book.notes[0].text = "Trim the long pause\n🌸 \"quotes\"".into();
        book.notes[0].layer = Layer::Top;
        book.notes[0].position = Some(Position { x: -1200, y: 40 });
        save(&path, &book).unwrap();
        save(&path, &book).unwrap();
        assert_eq!(load(&path).unwrap(), book);
    }

    #[test]
    fn damaged_file_is_kept() {
        let dir = folder("damaged");
        let path = dir.join("notes.json");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "{ half a file").unwrap();
        assert_eq!(load(&path).unwrap(), Book::default());
        let kept: Vec<_> = fs::read_dir(&dir).unwrap().map(|f| f.unwrap()).collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(fs::read_to_string(kept[0].path()).unwrap(), "{ half a file");
    }
}
