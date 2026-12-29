//! Ce que le jeu garde d'une partie à l'autre (AD_AdvSystemSaveProc), dans la
//! sauvegarde du portage :
//!
//! - « settings » : les réglages des options ([`OPTIONS`]) ;
//! - « flags » : les drapeaux spéciaux (fins vues, album complet, challenge
//!   ouvert et réussi…) ;
//! - « stats » : les mini-jeux déjà joués dans l'histoire
//!   (AD_MiniGamePlayRecord, un chiffre par mini-jeu), ce qui a été lu
//!   (AD_BRead) et les images de l'album (AD_CgLibCgRecord) ;
//! - « games » : les parties sauvegardées (la carte mémoire, [`Card`]).

use port_kit::save::{SETTINGS, STATS, Save, Value};

use crate::album::{Album, Cg};
use crate::bread::BRead;
use crate::options::Settings;
use crate::savedata::Card;

/// Les réglages, dans l'ordre des quinze octets du jeu.
const OPTIONS: [&str; 15] = [
    "music_volume",
    "effect_volume",
    "voice_volume",
    "skip_mode",
    "effect_cut",
    "vibration",
    "text_speed",
    "window_frame",
    "window_background",
    "skip_all_speed",
    "skip_all_stops",
    "skip_read_speed",
    "skip_read_stops",
    "auto_speed",
    "auto_stops",
];
const FLAGS: &str = "flags";
const PLAYED: &str = "played";
/// Les fiches de ce qui a été lu, dans l'ordre de la liste : le numéro du
/// script (un octet) et le mot (quatre, petit-boutiste), en hexadécimal.
const READ: &str = "read";
/// Les fiches de l'album : vue, vidéo (un octet chacun), numéro (deux,
/// petit-boutiste), en hexadécimal.
const ALBUM: &str = "album";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub special: Vec<(Vec<u8>, i16)>,
    pub played: [bool; 5],
    pub settings: Settings,
    pub read: BRead,
    pub album: Album,
    pub card: Card,
}

impl Record {
    pub fn read(save: &Save) -> Record {
        let special = save
            .group(FLAGS)
            .filter_map(|(name, value)| match value {
                Value::Number(v) => Some((name.as_bytes().to_vec(), *v as i16)),
                _ => None,
            })
            .collect();
        let digits = save.text(STATS, PLAYED).unwrap_or_default().as_bytes();
        let played = std::array::from_fn(|k| digits.get(k) == Some(&b'1'));
        let mut bytes = Settings::default().bytes();
        for (byte, key) in bytes.iter_mut().zip(OPTIONS) {
            if let Some(v) = save.number(SETTINGS, key) {
                *byte = v as u8;
            }
        }
        let hex = |key| from_hex(save.text(STATS, key).unwrap_or_default());
        let read = BRead::from_records(hex(READ).chunks_exact(5).map(|r| (r[0], u32::from_le_bytes([r[1], r[2], r[3], r[4]]))).collect());
        let cgs = hex(ALBUM).chunks_exact(4).map(|c| Cg { seen: c[0] != 0, movie: c[1] != 0, id: i16::from_le_bytes([c[2], c[3]]) }).collect();
        Record { special, played, settings: Settings::from_bytes(bytes), read, album: Album { cgs }, card: Card::read(save) }
    }

    pub fn write(&self, save: &mut Save) {
        for (name, value) in &self.special {
            save.set(FLAGS, &String::from_utf8_lossy(name), f64::from(*value));
        }
        let played: String = self.played.iter().map(|&p| if p { '1' } else { '0' }).collect();
        save.set(STATS, PLAYED, played.as_str());
        for (byte, key) in self.settings.bytes().into_iter().zip(OPTIONS) {
            save.set(SETTINGS, key, f64::from(byte));
        }
        let read = to_hex(self.read.records().iter().flat_map(|&(file, word)| std::iter::once(file).chain(word.to_le_bytes())));
        save.set(STATS, READ, read.as_str());
        let album = to_hex(self.album.cgs.iter().flat_map(|c| [u8::from(c.seen), u8::from(c.movie)].into_iter().chain(c.id.to_le_bytes())));
        save.set(STATS, ALBUM, album.as_str());
        self.card.write(save);
        save.flush();
    }
}

fn from_hex(text: &str) -> Vec<u8> {
    text.as_bytes().chunks_exact(2).filter_map(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()).collect()
}

fn to_hex(bytes: impl Iterator<Item = u8>) -> String {
    bytes.map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Écrit puis relu, le relevé ne change pas.
    #[test]
    fn round_trip() {
        let mut save = Save::default();
        let read = BRead::from_records(vec![(101, 0x0012_3400), (130, 0xFFFF_FFFF)]);
        let album = Album { cgs: vec![Cg { seen: true, movie: false, id: 3 }, Cg { seen: false, movie: true, id: 0x102 }] };
        let r = Record { special: vec![(b"comp_cg".to_vec(), 0), (b"ed_dokuro".to_vec(), 1)], played: [true, false, true, false, false], settings: Settings { text_speed: 8, ..Settings::default() }, read, album, card: Card::default() };
        r.write(&mut save);
        let back = Record::read(&save);
        assert_eq!(back.special, r.special);
        assert_eq!(back.played, r.played);
        assert_eq!(back.settings, r.settings);
        assert_eq!(back.read, r.read);
        assert_eq!(back.album, r.album);
    }
}
