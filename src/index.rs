//! A disposable, per-user metadata index. No file handles are held for photos.
use crate::{Item, catalog};
use exif::Tag;
use image::ImageFormat;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const FIELDS: [Tag; 6] = [
    Tag::LensModel,
    Tag::FocalLength,
    Tag::FNumber,
    Tag::ExposureTime,
    Tag::PhotographicSensitivity,
    Tag::ExposureBiasValue,
];
#[derive(Serialize, Deserialize)]
struct Record {
    w: u32,
    h: u32,
    place: String,
    latin: String,
    time: String,
    source: String,
    camera: String,
    coords: Option<(f64, f64)>,
    exposure: Vec<(usize, String)>,
    embedded: bool,
    animation: u8,
}
impl Record {
    fn encode(i: &Item) -> Option<Vec<u8>> {
        if i.w == 0 || i.h == 0 {
            return None;
        }
        serde_json::to_vec(&Self {
            w: i.w,
            h: i.h,
            place: i.place.clone(),
            latin: i.latin.clone(),
            time: i.time.clone(),
            source: i.source.into(),
            camera: i.camera.clone(),
            coords: i.coords,
            embedded: i.embedded,
            exposure: i
                .exposure
                .iter()
                .filter_map(|(tag, v)| Some((FIELDS.iter().position(|t| t == tag)?, v.clone())))
                .collect(),
            animation: match i.animation {
                Some(ImageFormat::Gif) => 1,
                Some(ImageFormat::Png) => 2,
                Some(ImageFormat::WebP) => 3,
                _ => 0,
            },
        })
        .ok()
    }
    fn restore(self, path: PathBuf, bytes: u64, modified: SystemTime) -> Option<Item> {
        crate::photo::check(self.w, self.h).ok()?;
        Some(Item {
            scan_rank: 0,
            path,
            w: self.w,
            h: self.h,
            bytes,
            modified: Some(modified),
            place: self.place,
            latin: self.latin,
            camera: self.camera,
            coords: self.coords,
            time: self.time,
            embedded: self.embedded,
            source: match self.source.as_str() {
                "拍摄" => "拍摄",
                "修改" => "修改",
                "示例" => "示例",
                _ => return None,
            },
            animation: match self.animation {
                0 => None,
                1 => Some(ImageFormat::Gif),
                2 => Some(ImageFormat::Png),
                3 => Some(ImageFormat::WebP),
                _ => return None,
            },
            exposure: self
                .exposure
                .into_iter()
                .filter_map(|(k, v)| Some((*FIELDS.get(k)?, v)))
                .collect(),
        })
    }
}
fn db_path() -> PathBuf {
    catalog::home().join("catalog-v1.sqlite")
}
fn stamp(t: SystemTime) -> Option<i64> {
    t.duration_since(UNIX_EPOCH)
        .ok()?
        .as_nanos()
        .try_into()
        .ok()
}
fn connect(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(Duration::from_millis(450))?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;
        CREATE TABLE IF NOT EXISTS photos(path BLOB PRIMARY KEY, size INTEGER, modified INTEGER, data BLOB) WITHOUT ROWID;")?;
    Ok(conn)
}
pub fn stats(clear: bool) -> Result<(u64, u64), String> {
    stats_at(db_path(), clear)
}
fn stats_at(path: PathBuf, clear: bool) -> Result<(u64, u64), String> {
    if !path.exists() {
        return Ok((0, 0));
    }
    let db = connect(&path).map_err(|e| e.to_string())?;
    if clear {
        db.execute_batch("DELETE FROM photos; VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")
            .map_err(|e| e.to_string())?;
    }
    let n = db
        .query_row("SELECT count(*) FROM photos", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let size = [path.clone(), path.with_extension("sqlite-wal")]
        .iter()
        .filter_map(|p| p.metadata().ok())
        .map(|m| m.len())
        .sum();
    Ok((n, size))
}
struct Pending {
    path: PathBuf,
    size: u64,
    modified: i64,
    data: Vec<u8>,
}
#[derive(Default)]
pub struct Index {
    db: Option<Connection>,
    pending: Vec<Pending>,
}
impl Index {
    pub fn open(enabled: bool) -> Self {
        if enabled && !cfg!(test) {
            Self::at(&db_path())
        } else {
            Self::default()
        }
    }
    fn at(path: &Path) -> Self {
        Self {
            db: connect(path).ok(),
            pending: vec![],
        }
    }
    fn lookup(&self, path: &Path, size: u64, modified: SystemTime) -> Option<Item> {
        let mut query = self
            .db
            .as_ref()?
            .prepare_cached("SELECT data FROM photos WHERE path=? AND size=? AND modified=?")
            .ok()?;
        let data: Vec<u8> = query
            .query_row(
                params![path.as_os_str().as_encoded_bytes(), size, stamp(modified)?],
                |r| r.get(0),
            )
            .ok()?;
        serde_json::from_slice::<Record>(&data)
            .ok()?
            .restore(path.to_owned(), size, modified)
    }
    fn remember(&mut self, item: &Item) {
        if let (Some(modified), Some(data)) = (item.modified.and_then(stamp), Record::encode(item))
        {
            self.pending.push(Pending {
                path: item.path.clone(),
                size: item.bytes,
                modified,
                data,
            });
        }
    }
    pub fn load(&mut self, path: PathBuf, force: bool) -> Item {
        if self.db.is_none() {
            return Item::load(path);
        }
        if !force {
            if let Ok(m) = path.metadata() {
                if let Some(hit) = m
                    .modified()
                    .ok()
                    .and_then(|t| self.lookup(&path, m.len(), t))
                {
                    return hit;
                }
            }
        }
        let item = Item::load(path);
        self.remember(&item);
        if self.pending.len() >= 128 {
            self.flush()
        }
        item
    }
    pub fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let rows = std::mem::take(&mut self.pending);
        let Some(db) = self.db.as_mut() else { return };
        // Do not hold a write lock while reading or decoding files.
        if let Ok(tx) = db.transaction() {
            if let Ok(mut stmt) =
                tx.prepare_cached("INSERT OR REPLACE INTO photos VALUES (?,?,?,?)")
            {
                for r in rows {
                    let _ = stmt.execute(params![
                        r.path.as_os_str().as_encoded_bytes(),
                        r.size,
                        r.modified,
                        r.data
                    ]);
                }
            }
            let _ = tx.commit();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn lookup_invalidates_and_round_trips() {
        let d = crate::tests::Directory::new();
        let file = d.0.join("测试.gif");
        let db = d.0.join("index.sqlite");
        image::DynamicImage::new_rgb8(19, 17).save(&file).unwrap();
        let mut writer = Index::at(&db);
        let mut item = writer.load(file.clone(), false);
        item.exposure.push((Tag::LensModel, "35 mm".into()));
        item.coords = Some((20., 42.));
        writer.remember(&item);
        writer.flush();
        let mut reader = Index::at(&db);
        let ts = item.modified.unwrap();
        let hit = reader.lookup(&file, item.bytes, ts).unwrap();
        assert_eq!(hit.animation, Some(ImageFormat::Gif));
        assert_eq!(hit.exposure, item.exposure);
        assert_eq!(hit.coords, item.coords);
        assert!(
            reader
                .lookup(&file, item.bytes, ts + Duration::from_millis(1))
                .is_none()
        );
        assert!(reader.lookup(&file, item.bytes + 1, ts).is_none());
        assert!(reader.load(file.clone(), true).exposure.is_empty());
        assert_eq!(stats_at(db.clone(), false).unwrap().0, 1);
        assert_eq!(stats_at(db.clone(), true).unwrap().0, 0);
        assert!(file.exists());
        assert!(reader.lookup(&file, item.bytes, ts).is_none());
        fs::write(&file, b"invalid").unwrap();
        assert_eq!(reader.load(file.clone(), false).w, 0);
        assert_eq!(Index::at(&d.0).load(file, false).w, 0);
    }
    #[test]
    #[ignore = "Local index throughput, excludes filesystem enumeration and image decoding"]
    fn benchmark_index() {
        use std::time::Instant;
        let dir = crate::tests::Directory::new();
        let file = dir.0.join("example.png");
        image::DynamicImage::new_rgb8(320, 210).save(&file).unwrap();
        let mut sample = Item::load(file);
        for n in [10_000, 50_000] {
            let mut index = Index::at(&dir.0.join(format!("{n}.sqlite")));
            let paths: Vec<_> = (0..n)
                .map(|i| dir.0.join(format!("2026/照片_{i}.png")))
                .collect();
            let start = Instant::now();
            for p in &paths {
                sample.path = p.clone();
                index.remember(&sample);
                if index.pending.len() == 128 {
                    index.flush()
                }
            }
            index.flush();
            let write = start.elapsed();
            let start = Instant::now();
            for p in &paths {
                assert!(
                    index
                        .lookup(p, sample.bytes, sample.modified.unwrap())
                        .is_some()
                );
            }
            println!(
                "SQLite {n} records: write {write:?}, read {:?}",
                start.elapsed()
            );
        }
    }
}
