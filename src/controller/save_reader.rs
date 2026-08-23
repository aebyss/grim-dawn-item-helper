use crate::model::{
    item::{Item, ItemQualityMetadata, ItemSlot},
    stats::ItemStats,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const SAVE_MAGIC: i32 = 0x5843_4447;

#[derive(Debug, Clone)]
pub struct SavedCharacter {
    pub name: String,
    pub path: PathBuf,
    pub equipped_items: Vec<Item>,
}

pub fn discover_characters() -> Vec<SavedCharacter> {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return Vec::new();
    };
    let userdata = home.join(".local/share/Steam/userdata");
    let mut saves = Vec::new();
    let Ok(users) = fs::read_dir(userdata) else {
        return saves;
    };
    for user in users.flatten() {
        let main = user.path().join("219990/remote/save/main");
        let Ok(characters) = fs::read_dir(main) else {
            continue;
        };
        for character in characters.flatten() {
            let path = character.path().join("player.gdc");
            if path.is_file() {
                match read_character(&path) {
                    Ok(save) => saves.push(save),
                    Err(error) => eprintln!("Could not read {}: {error}", path.display()),
                }
            }
        }
    }
    saves.sort_by_key(|save| save.name.to_lowercase());
    saves.dedup_by(|a, b| a.path == b.path);
    saves
}

pub fn read_character(path: &Path) -> Result<SavedCharacter, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let mut reader = CryptoReader::new(bytes);
    reader.read_key()?;
    let magic = reader.int()?;
    let header_version = reader.int()?;
    if magic != SAVE_MAGIC || (header_version != 1 && header_version != 2) {
        return Err(format!(
            "unsupported player.gdc header {magic:#x}/{header_version}"
        ));
    }
    let name = reader.wstring()?;
    reader.byte()?; // sex
    reader.string()?; // class id
    reader.int()?; // level
    reader.byte()?; // hardcore
    if header_version == 2 {
        reader.byte()?; // expansion character marker
    }
    if reader.int_without_key_update()? != 0 {
        return Err("unsupported player.gdc header marker".into());
    }
    let version = reader.int()?;
    if version != 6 && version != 7 && version != 8 {
        return Err(format!("unsupported player.gdc version {version}"));
    }
    for _ in 0..16 {
        reader.byte()?;
    }
    reader.skip_block(1)?; // character state (not needed for equipment)
    reader.skip_block(2)?; // biography/stats (not needed for equipment)
    let equipped_items = read_inventory(&mut reader)?;
    Ok(SavedCharacter {
        name,
        path: path.to_owned(),
        equipped_items,
    })
}

fn read_inventory(reader: &mut CryptoReader) -> Result<Vec<Item>, String> {
    reader.block_start(3)?;
    let version = reader.int()?;
    if version != 4 && version != 11 {
        return Err(format!("unsupported inventory version {version}"));
    }
    let available = reader.byte()? == 1;
    let mut equipped = Vec::new();
    if available {
        let sack_count = reader.int()?.max(0) as usize;
        reader.int()?;
        reader.int()?;
        for _ in 0..sack_count {
            read_sack(reader, version)?;
        }
        let use_alternate = reader.byte()? != 0;
        for _ in 0..12 {
            push_item(
                &mut equipped,
                read_item(reader, ItemKind::Equipped, version)?,
            );
        }
        reader.byte()?;
        let mut weapons_one = Vec::new();
        for _ in 0..2 {
            push_item(
                &mut weapons_one,
                read_item(reader, ItemKind::Equipped, version)?,
            );
        }
        reader.byte()?;
        let mut weapons_two = Vec::new();
        for _ in 0..2 {
            push_item(
                &mut weapons_two,
                read_item(reader, ItemKind::Equipped, version)?,
            );
        }
        equipped.extend(if use_alternate {
            weapons_two
        } else {
            weapons_one
        });
    }
    reader.block_end()?;
    Ok(equipped)
}

fn read_sack(reader: &mut CryptoReader, version: i32) -> Result<(), String> {
    reader.block_start(0)?;
    reader.byte()?;
    let count = reader.int()?.max(0) as usize;
    for _ in 0..count {
        read_item(reader, ItemKind::Inventory, version)?;
    }
    reader.block_end()
}

#[derive(Clone, Copy)]
enum ItemKind {
    Inventory,
    Equipped,
}

fn read_item(reader: &mut CryptoReader, kind: ItemKind, version: i32) -> Result<Item, String> {
    let base_item = reader.string()?;
    let prefix = nonempty(reader.string()?);
    let suffix = nonempty(reader.string()?);
    let modifier = nonempty(reader.string()?);
    reader.string()?; // transmute record only changes appearance
    let seed = reader.int()? as u32;
    let component = nonempty(reader.string()?);
    let completion_bonus = nonempty(reader.string()?);
    reader.int()?;
    let augment = nonempty(reader.string()?);
    let ascendant = if version >= 8 {
        let record = nonempty(reader.string()?);
        reader.int()?; // ascendant rerolls
        record
    } else {
        None
    };
    reader.int()?;
    reader.int()?;
    let seed_rerolls = if version >= 8 {
        reader.int()? as u32
    } else {
        0
    };
    if version >= 11 {
        reader.int()?; // affix rerolls
    }
    reader.int()?;
    reader.int()?;
    match kind {
        ItemKind::Inventory => {
            reader.int()?;
            reader.int()?;
        }
        ItemKind::Equipped => {
            reader.byte()?;
        }
    }
    Ok(Item {
        name: String::new(),
        base_item,
        prefix,
        suffix,
        additional_records: [modifier, component, completion_bonus, augment, ascendant]
            .into_iter()
            .flatten()
            .collect(),
        seed,
        seed_rerolls,
        slot: ItemSlot::Unknown,
        stats: ItemStats::default(),
        skill_bonuses: vec![],
        quality: ItemQualityMetadata::default(),
    })
}

fn nonempty(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}
fn push_item(items: &mut Vec<Item>, item: Item) {
    if !item.base_item.is_empty() {
        items.push(item);
    }
}

struct CryptoReader {
    data: Vec<u8>,
    cursor: usize,
    key: u32,
    table: [u32; 256],
}

impl CryptoReader {
    fn new(data: Vec<u8>) -> Self {
        Self {
            data,
            cursor: 0,
            key: 0,
            table: [0; 256],
        }
    }
    fn raw_u32(&mut self) -> Result<u32, String> {
        let bytes: [u8; 4] = self
            .data
            .get(self.cursor..self.cursor + 4)
            .ok_or("unexpected end of player.gdc")?
            .try_into()
            .unwrap();
        self.cursor += 4;
        Ok(u32::from_le_bytes(bytes))
    }
    fn read_key(&mut self) -> Result<(), String> {
        self.key = self.raw_u32()? ^ 0x5555_5555;
        let mut value = self.key;
        for entry in &mut self.table {
            value = value.rotate_right(1).wrapping_mul(39_916_801);
            *entry = value;
        }
        Ok(())
    }
    fn update(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.key ^= self.table[*byte as usize];
        }
    }
    fn uint(&mut self) -> Result<u32, String> {
        let raw = self.raw_u32()?;
        let value = raw ^ self.key;
        self.update(&raw.to_le_bytes());
        Ok(value)
    }
    fn int(&mut self) -> Result<i32, String> {
        Ok(self.uint()? as i32)
    }
    fn int_without_key_update(&mut self) -> Result<i32, String> {
        Ok((self.raw_u32()? ^ self.key) as i32)
    }
    fn byte(&mut self) -> Result<u8, String> {
        let raw = *self
            .data
            .get(self.cursor)
            .ok_or("unexpected end of player.gdc")?;
        self.cursor += 1;
        let value = raw ^ self.key as u8;
        self.update(&[raw]);
        Ok(value)
    }
    fn string(&mut self) -> Result<String, String> {
        let len = self.uint()? as usize;
        let raw = self
            .data
            .get(
                self.cursor
                    ..self
                        .cursor
                        .checked_add(len)
                        .ok_or("invalid string length")?,
            )
            .ok_or("invalid player.gdc string")?
            .to_vec();
        self.cursor += len;
        let decoded: Vec<u8> = raw
            .iter()
            .map(|byte| {
                let value = *byte ^ self.key as u8;
                self.update(&[*byte]);
                value
            })
            .collect();
        Ok(String::from_utf8_lossy(&decoded).into_owned())
    }
    fn wstring(&mut self) -> Result<String, String> {
        let len = self.uint()? as usize;
        let byte_len = len.checked_mul(2).ok_or("invalid wide string length")?;
        let raw = self
            .data
            .get(
                self.cursor
                    ..self
                        .cursor
                        .checked_add(byte_len)
                        .ok_or("invalid wide string length")?,
            )
            .ok_or("invalid player.gdc wide string")?
            .to_vec();
        self.cursor += byte_len;
        let decoded: Vec<u8> = raw
            .iter()
            .map(|byte| {
                let value = *byte ^ self.key as u8;
                self.update(&[*byte]);
                value
            })
            .collect();
        let units = decoded
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect::<Vec<_>>();
        Ok(String::from_utf16_lossy(&units))
    }
    fn block_start(&mut self, expected: i32) -> Result<(), String> {
        let actual = self.int()?;
        self.int_without_key_update()?;
        if actual == expected {
            Ok(())
        } else {
            Err(format!("expected save block {expected}, found {actual}"))
        }
    }
    fn block_end(&mut self) -> Result<(), String> {
        if self.int_without_key_update()? == 0 {
            Ok(())
        } else {
            Err("invalid save block ending".into())
        }
    }
    fn skip_block(&mut self, expected: i32) -> Result<(), String> {
        let actual = self.int()?;
        let length = self.int_without_key_update()?;
        if actual != expected || length < 0 {
            return Err(format!("invalid save block {actual}/{length}"));
        }
        let length = length as usize;
        let raw = self
            .data
            .get(
                self.cursor
                    ..self
                        .cursor
                        .checked_add(length)
                        .ok_or("invalid block length")?,
            )
            .ok_or("truncated save block")?
            .to_vec();
        self.cursor += length;
        self.update(&raw);
        self.block_end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_available_cloud_save() {
        let saves = discover_characters();
        if std::path::Path::new("/home/edo/.local/share/Steam/userdata").exists() {
            assert!(!saves.is_empty(), "installed cloud saves should be parsed");
            assert!(saves.iter().any(|save| save.name == "Burovarni"));
            assert!(saves.iter().any(|save| save.name == "Perun"));
        }
        assert!(saves.iter().all(|save| !save.name.is_empty()));
        assert!(saves.is_empty() || saves.iter().any(|save| !save.equipped_items.is_empty()));
    }
}
