use crate::model::{
    item::{AffixQuality, Item, ItemQualityMetadata, ItemSlot},
    stats::ItemStats,
};
use std::{
    net::UdpSocket,
    sync::mpsc::{self, Receiver},
    time::Duration,
};

pub const PICKUP_PORT: u16 = 39741;

#[derive(Debug)]
pub enum PickupEvent {
    Status(String),
    Item(Item),
    Equipped(Item),
}

pub fn start_pickup_listener() -> Receiver<PickupEvent> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let socket = match UdpSocket::bind(("127.0.0.1", PICKUP_PORT)) {
            Ok(socket) => socket,
            Err(error) => {
                let _ = sender.send(PickupEvent::Status(format!(
                    "Hook listener unavailable: {error}"
                )));
                return;
            }
        };
        let _ = sender.send(PickupEvent::Status(format!(
            "Waiting for pickup hook on UDP {PICKUP_PORT}"
        )));
        let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
        let mut buffer = [0u8; 8192];
        loop {
            match socket.recv_from(&mut buffer) {
                Ok((length, _)) => {
                    let message = String::from_utf8_lossy(&buffer[..length]);
                    if let Some(status) = message.strip_prefix("GD_STATUS\t") {
                        let _ = sender.send(PickupEvent::Status(status.into()));
                    } else if message.starts_with("GD_EQUIP\t") {
                        if let Some(item) = parse_item_message(&message, "GD_EQUIP") {
                            let _ = sender.send(PickupEvent::Equipped(item));
                        }
                    } else if let Some(item) = parse_pickup_message(&message) {
                        let _ = sender.send(PickupEvent::Item(item));
                    }
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                    ) => {}
                Err(error) => {
                    let _ =
                        sender.send(PickupEvent::Status(format!("Hook listener error: {error}")));
                    break;
                }
            }
        }
    });
    receiver
}

pub fn parse_pickup_message(message: &str) -> Option<Item> {
    parse_item_message(message, "GD_ITEM")
}

fn parse_item_message(message: &str, message_type: &str) -> Option<Item> {
    let fields: Vec<_> = message.trim().split('\t').collect();
    if fields.len() < 10 || fields[0] != message_type {
        return None;
    }
    let base = fields[1].to_string();
    let prefix = nonempty(fields[2]);
    let suffix = nonempty(fields[3]);
    let seed = fields[4].parse().ok()?;
    let seed_rerolls = fields[8].parse().unwrap_or(0);
    let record_label = |record: &str| {
        record
            .rsplit('/')
            .next()
            .unwrap_or(record)
            .trim_end_matches(".dbr")
            .replace('_', " ")
    };
    let mut parts = vec![];
    if let Some(value) = &prefix {
        parts.push(record_label(value));
    }
    parts.push(record_label(&base));
    if let Some(value) = &suffix {
        parts.push(record_label(value));
    }
    let name = parts.join(" · ");
    let affix = |record: String| AffixQuality {
        name: record,
        quality: 70.0,
        damage_types: vec![],
    };
    Some(Item {
        name,
        base_item: base.clone(),
        prefix: prefix.clone(),
        suffix: suffix.clone(),
        additional_records: vec![],
        seed,
        seed_rerolls,
        slot: ItemSlot::Unknown,
        stats: ItemStats::default(),
        skill_bonuses: vec![],
        quality: ItemQualityMetadata {
            base_quality: 60.0,
            base_damage_types: vec![],
            prefix: prefix.map(affix),
            suffix: suffix.map(affix),
        },
    })
}

fn nonempty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_hook_record() {
        let item = parse_pickup_message("GD_ITEM\trecords/items/gearweapons/test.dbr\trecords/items/prefix/physical.dbr\trecords/items/suffix/ruin.dbr\t42\t1\t\t\t0\t0").unwrap();
        assert_eq!(item.base_item, "records/items/gearweapons/test.dbr");
        assert!(item.prefix.is_some());
        assert!(item.name.contains("physical"));
    }
}
