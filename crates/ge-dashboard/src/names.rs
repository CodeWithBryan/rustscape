//! Item names: a JSON file (`--item-names`), the revision 530 cache
//! (`--cache`, through rs09-cache and rs09-client-data's `ItemType`
//! decoder), or `Item <id>`.
use rs09_cache::Limits;
use rs09_cache::archive::Archive;
use rs09_cache::store::{StorageMode, Store};
use rs09_client_data::item::ItemType;
use std::collections::HashMap;
use std::path::Path;

/// The js5 archive of item (obj) configs; item `id` is group `id >> 8`,
/// file `id & 0xff`.
const OBJ_ARCHIVE: u8 = 19;

#[derive(Clone, Debug, Default)]
pub struct Names(HashMap<i64, String>);
impl Names {
    pub fn get(&self, id: i64) -> String {
        self.0
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("Item {id}"))
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Names from `other` override this set's.
    pub fn extend(&mut self, other: Names) {
        self.0.extend(other.0);
    }
    pub fn from_map(map: HashMap<i64, String>) -> Self {
        Self(map)
    }

    /// `{"4151": "Abyssal whip", ...}` or `[{"id": 4151, "name": "..."}, ...]`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let mut map = HashMap::new();
        match value {
            serde_json::Value::Object(o) => {
                for (k, v) in o {
                    let id = k
                        .trim()
                        .parse::<i64>()
                        .map_err(|_| format!("bad item id {k:?}"))?;
                    let name = v
                        .as_str()
                        .ok_or_else(|| format!("item {id}: name is not a string"))?;
                    map.insert(id, name.to_string());
                }
            }
            serde_json::Value::Array(a) => {
                for entry in a {
                    let id = entry["id"].as_i64().ok_or("an entry has no numeric id")?;
                    let name = entry["name"]
                        .as_str()
                        .ok_or_else(|| format!("item {id}: no name"))?;
                    map.insert(id, name.to_string());
                }
            }
            _ => return Err("expected an object or an array".into()),
        }
        Ok(Self(map))
    }

    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Decodes every item definition of the cache directory and keeps the
    /// names; a noted item takes its unnoted item's name plus " (noted)".
    pub fn from_cache(dir: &Path) -> Result<Self, String> {
        let limits = Limits::default();
        let store = Store::open(dir, StorageMode::File, limits)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
        let archive = Archive::open(store, OBJ_ARCHIVE, None, limits)
            .map_err(|e| format!("{}: item archive: {e:?}", dir.display()))?;
        let mut types: HashMap<i64, ItemType> = HashMap::new();
        for group in &archive.index.groups {
            let Ok(Some(files)) = archive.group(group.id, [0; 4]) else {
                continue;
            };
            for (file, data) in files.iter() {
                let id = (i64::from(group.id) << 8) | i64::from(file);
                if let Ok((t, _)) = ItemType::decode(id as i32, data) {
                    types.insert(id, t);
                }
            }
        }
        let mut map = HashMap::new();
        for (id, t) in &types {
            let name = if t.certtemplate != -1 {
                match types.get(&i64::from(t.certlink)) {
                    Some(link) => format!("{} (noted)", link.name),
                    None => continue,
                }
            } else {
                t.name.clone()
            };
            if !name.is_empty() && name != "null" {
                map.insert(*id, name);
            }
        }
        if map.is_empty() {
            return Err(format!("{}: no item names decoded", dir.display()));
        }
        Ok(Self(map))
    }
}
