//! L'ISO originale du joueur, reconnue à son CRC32 pour ne jouer que la bonne
//! version. Ses fichiers sont lus directement sur le disque ISO 9660.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Mutex;

use port_kit::original::{Original, find};

/// « Game ni Natta yo! Dokuro-chan ~Kenkou Shindan Daisakusen~ » (SLPM-66186).
const DISC: Original = Original { crc32: 0xB9F5_F0C5, size: Some(1_487_536_128) };
pub const SECTOR: u64 = 2048;

pub struct Iso {
    file: Mutex<File>,
    /// Chemin (« UNION/BAT.UNI ») : premier secteur et taille en octets.
    files: HashMap<String, (u32, u32)>,
}

impl Iso {
    /// L'ISO, et sa marque à retenir pour ne plus la vérifier, ou un message
    /// pour le joueur. `path` est le chemin que donne le joueur, `known` la
    /// marque retenue. En debug, l'ISO est aussi cherchée à la racine du dépôt.
    pub fn load(path: &str, known: &str) -> Result<(Iso, String), String> {
        let files = find(path, "iso", cfg!(debug_assertions).then_some(env!("CARGO_MANIFEST_DIR")));
        if files.is_empty() {
            return Err("The original disc image (ISO) of Game ni Natta yo! Dokuro-chan was not found.\n\nPut it next to this executable.".to_string());
        }
        let (file, stamp) = DISC
            .recognise(&files, known)
            .ok_or_else(|| format!("No disc image found is the expected version (CRC32 {:08X}).\n\nThis port needs the original Game ni Natta yo! Dokuro-chan (SLPM-66186).", DISC.crc32))?;
        let iso = Iso::open(&file).ok_or_else(|| format!("{}: unreadable disc image", file.display()))?;
        Ok((iso, stamp))
    }

    fn open(path: &Path) -> Option<Iso> {
        let mut iso = Iso { file: Mutex::new(File::open(path).ok()?), files: HashMap::new() };
        iso.read_directory()?;
        Some(iso)
    }

    /// Les tests : l'ISO à la racine du dépôt, sans vérification (aucune si
    /// elle n'y est pas).
    #[cfg(test)]
    pub fn for_tests() -> Option<Iso> {
        Iso::open(port_kit::original::in_dir(env!("CARGO_MANIFEST_DIR").as_ref(), "iso").first()?)
    }

    /// Des octets du disque, depuis un secteur.
    pub fn read(&self, sector: u64, offset: u64, len: usize) -> Option<Vec<u8>> {
        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        file.seek(SeekFrom::Start(sector * SECTOR + offset)).ok()?;
        let mut out = vec![0; len];
        file.read_exact(&mut out).ok()?;
        Some(out)
    }

    /// Premier secteur et taille d'un fichier du disque.
    pub fn file(&self, path: &str) -> Option<(u32, u32)> {
        self.files.get(path).copied()
    }

    /// Le répertoire ISO 9660, depuis le descripteur primaire (secteur 16).
    fn read_directory(&mut self) -> Option<()> {
        let pvd = self.read(16, 0, SECTOR as usize)?;
        let root = pvd.get(156..156 + 34)?;
        let mut pending = vec![(u32_at(root, 2)?, u32_at(root, 10)?, String::new())];
        while let Some((lba, size, path)) = pending.pop() {
            let data = self.read(u64::from(lba), 0, size as usize)?;
            let mut pos = 0;
            while pos < data.len() {
                let n = usize::from(data[pos]);
                if n == 0 {
                    // Fin des entrées de ce secteur : le suivant.
                    pos = (pos / SECTOR as usize + 1) * SECTOR as usize;
                    continue;
                }
                let rec = data.get(pos..pos + n)?;
                pos += n;
                let name = rec.get(33..33 + usize::from(rec[32]))?;
                if name == [0] || name == [1] {
                    continue;
                }
                let name = String::from_utf8_lossy(name);
                let name = name.split(';').next().unwrap_or_default();
                let full = if path.is_empty() { name.to_string() } else { format!("{path}/{name}") };
                if rec[25] & 2 != 0 {
                    pending.push((u32_at(rec, 2)?, u32_at(rec, 10)?, full));
                } else {
                    self.files.insert(full, (u32_at(rec, 2)?, u32_at(rec, 10)?));
                }
            }
        }
        Some(())
    }
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
