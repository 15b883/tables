//! The tables a person keeps, saved as they work: a preferences file natively, `localStorage` in
//! a browser.

#[cfg(not(target_arch = "wasm32"))]
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use rune::prefs::Prefs;
use serde::{Deserialize, Serialize};

use crate::engine::{Cell, Pos, Sheet, Style};
#[cfg(not(target_arch = "wasm32"))]
use crate::sync::Synced;

pub struct Doc {
    pub id: String,
    pub title: String,
    /// Milliseconds since 1970, UTC.
    pub modified: i64,
    pub sheet: Sheet,
    pub undo: Vec<(Sheet, Selection)>,
    pub redo: Vec<(Sheet, Selection)>,
    pub sel: Selection,
}

/// The active cell, and the opposite corner of the rectangle selected from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub active: Pos,
    pub far: Pos,
}

impl Selection {
    pub const fn cell(p: Pos) -> Self {
        Self { active: p, far: p }
    }

    pub fn rect(&self) -> crate::engine::Rect {
        crate::engine::Rect::new(self.active, self.far)
    }
}

impl Doc {
    pub fn new(id: String, title: String, modified: i64, sheet: Sheet) -> Self {
        Self {
            id,
            title,
            modified,
            sheet,
            undo: Vec::new(),
            redo: Vec::new(),
            sel: Selection::cell(Pos::new(0, 0)),
        }
    }

    /// Selects as much of `sel` as is on the sheet.
    pub fn select(&mut self, sel: Selection) {
        let (cols, rows) = (self.sheet.cols(), self.sheet.rows());
        let clamp = |p: Pos| Pos::new(p.col.min(cols - 1), p.row.min(rows - 1));
        self.sel = Selection {
            active: clamp(sel.active),
            far: clamp(sel.far),
        };
    }
}

/// A table as written to disk.
#[derive(Clone, Serialize, Deserialize)]
pub struct Saved {
    pub title: String,
    pub modified: i64,
    header: bool,
    widths: Vec<(u32, f32)>,
    cells: Vec<(u32, u32, String, Style)>,
}

impl Saved {
    pub fn of(doc: &Doc) -> Self {
        Self {
            title: doc.title.clone(),
            modified: doc.modified,
            header: doc.sheet.header,
            widths: doc.sheet.widths().iter().map(|(c, w)| (*c, *w)).collect(),
            cells: doc
                .sheet
                .cells()
                .iter()
                .map(|(p, c)| (p.col, p.row, c.input.to_string(), c.style))
                .collect(),
        }
    }

    pub fn parse(json: &str) -> Option<Self> {
        serde_json::from_str(json).ok()
    }

    pub fn json(&self) -> String {
        serde_json::to_string(self).expect("a table has no maps with odd keys")
    }

    pub fn sheet(self) -> Sheet {
        let mut sheet = Sheet::default();
        sheet.header = self.header;
        for (col, w) in self.widths {
            sheet.set_width(col, w);
        }
        for (col, row, input, style) in self.cells {
            sheet.put(
                Pos::new(col, row),
                Cell {
                    input: input.into(),
                    style,
                },
            );
        }
        sheet
    }
}

const IDS: &str = "tables";

fn key(id: &str) -> String {
    format!("table.{id}")
}

pub fn load(prefs: &Prefs) -> Option<Vec<Doc>> {
    let ids: String = prefs.get(IDS)?;
    let docs = ids.split_whitespace().filter_map(|id| {
        let saved = Saved::parse(&prefs.get::<String>(&key(id))?)?;
        let (title, modified) = (saved.title.clone(), saved.modified);
        Some(Doc::new(id.into(), title, modified, saved.sheet()))
    });
    Some(docs.collect())
}

pub fn save(prefs: &mut Prefs, doc: &Doc) -> bool {
    prefs.set(&key(&doc.id), &Saved::of(doc).json()).is_ok()
}

/// Every table as written, by id.
#[cfg(not(target_arch = "wasm32"))]
pub fn raw(prefs: &Prefs) -> BTreeMap<String, String> {
    let ids: String = prefs.get(IDS).unwrap_or_default();
    ids.split_whitespace()
        .filter_map(|id| Some((id.to_string(), prefs.get(&key(id))?)))
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
const FOLDER: &str = "folder";
#[cfg(not(target_arch = "wasm32"))]
const SYNCED: &str = "synced";

/// The folder tables are kept in step with, and what was last agreed with it.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_link(prefs: &Prefs) -> (Option<PathBuf>, Synced) {
    let synced = prefs.get::<String>(SYNCED);
    (
        prefs.get::<String>(FOLDER).map(PathBuf::from),
        (synced.and_then(|s| serde_json::from_str(&s).ok())).unwrap_or_default(),
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_link(prefs: &mut Prefs, dir: Option<&Path>, synced: &Synced) {
    let Some(dir) = dir else {
        prefs.remove(FOLDER).ok();
        prefs.remove(SYNCED).ok();
        return;
    };
    let synced = serde_json::to_string(synced).unwrap_or_default();
    prefs.set(SYNCED, &synced).ok();
    prefs.set(FOLDER, &dir.to_string_lossy().into_owned()).ok();
}

pub fn save_ids(prefs: &mut Prefs, docs: &[Doc]) -> bool {
    let ids: Vec<&str> = docs.iter().map(|d| d.id.as_str()).collect();
    prefs.set(IDS, &ids.join(" ")).is_ok()
}

pub fn remove(prefs: &mut Prefs, id: &str) -> bool {
    prefs.remove(&key(id)).is_ok()
}
