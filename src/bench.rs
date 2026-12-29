//! Le banc : le code d'origine des mini-jeux (SLPM_661.86, lu dans l'ISO)
//! tourne dans un interpréteur ([`ee`]) à côté du portage, avec les mêmes
//! touches et les mêmes nombres aléatoires. À chaque image, ce qu'ils
//! dessinent (décor, effets, caméra), leurs bruitages et leurs voix doivent
//! être les mêmes, et le résultat à la fin. Le moteur d'origine tourne aussi :
//! il n'est coupé qu'au dessin (MkGsSet2D_*), à la manette et au pilote du son.

mod ee;

use std::sync::Arc;

use crate::audio::Audio;
use crate::data::{self, Uni};
use crate::engine::{BUTTONS, Button, Input, Rng, SCREEN};
use crate::gfx::{self, Blend, Gfx, Sprite};
use crate::mini::{self, Minigame};
use crate::options::Settings;
use crate::original::Iso;
use crate::sys::{Heard, Sys};
use crate::{bat, card, catch, mogura, run, trig};

use ee::Ee;

/// Le registre gp du jeu.
const GP: u32 = 0x36_D6F0;

const ET_LIB_INIT: u32 = 0x10_1040;
const AD_EFFECT_INIT: u32 = 0x1A_B4A0;
const AD_EFFECT_PROC: u32 = 0x1A_AF50;
const AD_EFFECT_TRAN: u32 = 0x1A_9F10;
const AD_BG_INIT: u32 = 0x1B_1C30;
const AD_CAMERA_INIT: u32 = 0x1C_B6E0;
const AD_CAMERA_PROC: u32 = 0x1C_A970;
const AD_GP_INIT: u32 = 0x1B_BEB0;
const AD_SE_PROC: u32 = 0x1D_2B30;
const AD_MINIGAME_INIT: u32 = 0x17_F500;
/// Les bruitages en attente : note, retard, volume (50 fiches de trois mots de
/// 16 bits).
const SE_RESERVED: u32 = 0x1DA_71B0;
/// Le personnage, le mini-jeu, le résultat, le challenge, les points.
const CHARA: u32 = 0x1AD_B3CE;
const TYPE: u32 = 0x1AD_B3CF;
const RESULT: u32 = 0x1AD_B3D0;
const MODE: u32 = 0x1AD_B3D1;
const POINTS: u32 = 0x1AD_B40E;

/// Vsys_SetTex, Vvt_SetTex, et les tailles des images.
const VSYS_SET_TEX: u32 = 0x10_41D0;
const VVT_SET_TEX: u32 = 0x10_4800;
const VSYS_GET_WIDTH: u32 = 0x10_4130;
const VSYS_GET_HEIGHT: u32 = 0x10_4090;
const VVT_GET_WIDTH: u32 = 0x10_4760;
const VVT_GET_HEIGHT: u32 = 0x10_46C0;
/// Les fiches des images de VAAS (0x30 octets) : largeur, hauteur.
const VAAS_SIZES: u32 = 0x1AD_9B46;

/// Mini_*Start, Mini_*Proc et Mini_*Tran, dans l'ordre des mini-jeux du
/// portage.
const GAMES: [(&str, [u32; 3]); 5] = [
    ("filet", [0x19_01E0, 0x18_EAC0, 0x18_DD70]),
    ("course", [0x19_5420, 0x19_3D10, 0x19_2530]),
    ("memory", [0x18_A4E0, 0x18_8320, 0x18_7060]),
    ("attrape", [0x18_D830, 0x18_C740, 0x18_BA70]),
    ("batte", [0x18_61F0, 0x18_4790, 0x18_2AA0]),
];

/// Une image d'un mini-jeu : son nom et sa taille. Son rang est son numéro, le
/// même des deux côtés.
#[derive(Clone)]
struct Texture {
    name: &'static str,
    size: (f32, f32),
}

fn textures(iso: &Iso) -> Vec<Texture> {
    let sets = [&mogura::TEXTURES[..], &run::TEXTURES, &card::TEXTURES, &catch::TEXTURES, &bat::TEXTURES];
    let mut out = Vec::new();
    for (set, game) in sets.into_iter().zip(mini::GAMES) {
        let uni = Uni::open(iso, game.0).expect(game.0);
        for &(name, index) in set {
            let image = uni.read(iso, index).and_then(|d| data::art2(&d)).expect(name);
            out.push(Texture { name, size: (image.width as f32, image.height as f32) });
        }
    }
    out
}

fn texture_id(k: usize) -> miniquad::TextureId {
    miniquad::TextureId::from_raw_id(miniquad::RawId::OpenGl(k as u32))
}

/// Le jeu d'origine, et ce qu'il demande pendant une image.
struct Original {
    ee: Ee,
    input: Input,
    rng: Rng,
    textures: Vec<Texture>,
    heard: Vec<Heard>,
    drawn: Vec<Sprite>,
    /// Le dessin en cours, et la taille de son image.
    sprite: Sprite,
    size: (f32, f32),
}

fn blank() -> Sprite {
    Sprite { texture: None, corners: [(0.0, 0.0); 4], uv: [(0.0, 0.0); 4], color: [0.0; 4], blend: Blend::Normal, prio: 0 }
}

impl Original {
    fn new(iso: &Iso, textures: &[Texture], seed: u64) -> Original {
        let (sector, size) = iso.file("SLPM_661.86").expect("SLPM_661.86");
        let elf = iso.read(u64::from(sector), 0, size as usize).expect("lecture de SLPM_661.86");
        let mut game = Original { ee: Ee::new(&elf, GP), input: Input::default(), rng: Rng::new(seed), textures: textures.to_vec(), heard: Vec::new(), drawn: Vec::new(), sprite: blank(), size: (1.0, 1.0) };
        for init in [ET_LIB_INIT, AD_GP_INIT, AD_EFFECT_INIT, AD_CAMERA_INIT, AD_BG_INIT, AD_MINIGAME_INIT] {
            game.call(init, &[]);
        }
        for k in 0..50 * 6 {
            game.ee.set_u8(SE_RESERVED + k, 0xFF);
        }
        for (k, t) in textures.iter().enumerate() {
            let at = VAAS_SIZES + 0x30 * k as u32;
            game.ee.set_u16(at, t.size.0 as u16);
            game.ee.set_u16(at + 2, t.size.1 as u16);
        }
        game
    }

    fn call(&mut self, address: u32, args: &[i32]) -> i32 {
        self.ee.enter(address, args);
        while !self.ee.stopped() {
            if self.ee.step() && !self.ee.stopped() {
                self.service();
            }
        }
        self.ee.r[2] as i32
    }

    /// Ce que le banc fait à la place du jeu : la bibliothèque C, la manette,
    /// les textures, le dessin du GS, le pilote du son.
    fn service(&mut self) {
        let ee = &mut self.ee;
        let [a0, a1, a2, a3] = [ee.arg(0), ee.arg(1), ee.arg(2), ee.arg(3)];
        let result = match ee.pc {
            // memset, sprintf (des %d et des %s), strcmp, strcpy, rand.
            0x11_57C0 => {
                for k in 0..a2 {
                    ee.set_u8((a0 + k) as u32, a1 as u8);
                }
                a0
            }
            0x11_7318 => {
                let format = ee.text(a1 as u32);
                let mut out = String::new();
                for (k, part) in format.split('%').enumerate() {
                    match part.chars().next() {
                        _ if k == 0 => out.push_str(part),
                        Some('d') => out.push_str(&format!("{}{}", ee.arg(1 + k), &part[1..])),
                        Some('s') => out.push_str(&format!("{}{}", ee.text(ee.arg(1 + k) as u32), &part[1..])),
                        _ => panic!("format {format}"),
                    }
                }
                ee.set_text(a0 as u32, &out);
                out.len() as i32
            }
            0x11_7648 => i32::from(ee.text(a0 as u32) != ee.text(a1 as u32)),
            0x11_7790 => {
                let text = ee.text(a1 as u32);
                ee.set_text(a0 as u32, &text);
                a0
            }
            0x11_6A50 => self.rng.next(),
            // AD_InputKey, AD_InputKey2, AD_InputDirect, AD_InputAnalogLY et LX.
            0x1B_C8A0 => i32::from(self.input.key(a0)),
            0x1B_C710 => {
                if self.input.held(a0 as usize, 0) && self.input.key(a0) {
                    1
                } else if a1 >= 0 && self.input.held(a0 as usize, a1 as u32) {
                    2
                } else {
                    0
                }
            }
            0x1B_CEE0 => i32::from(self.input.direct(a0, a1 as u32, a2.unsigned_abs(), a3 == 1)),
            0x1B_CE20 | 0x1B_CE80 => 0,
            // AD_PadVib, AD_GpAr2Up.
            0x1B_C2D0 | 0x1B_BB80 => 0,
            // VAAS_GetId, Vsys_GetId, Vvt_GetId ; les tailles ; le choix
            // d'une texture (MkGsSet2D_VASS, Vsys_SetTex, Vvt_SetTex).
            0x17_E290 | 0x10_42B0 | 0x10_48F0 => {
                let name = ee.text(a0 as u32);
                self.textures.iter().position(|t| t.name == name).map_or(-1, |k| k as i32)
            }
            0x17_7920 | VSYS_SET_TEX | VVT_SET_TEX => {
                self.sprite.texture = Some(texture_id(a0 as usize));
                self.size = self.textures[a0 as usize].size;
                0
            }
            VSYS_GET_WIDTH | VVT_GET_WIDTH => self.textures[a0 as usize].size.0 as i32,
            VSYS_GET_HEIGHT | VVT_GET_HEIGHT => self.textures[a0 as usize].size.1 as i32,
            // MkGsSet2D_* : sans texture, le rectangle source, la place (d'un
            // bloc, ou coin par coin), la couleur, le mélange, la fin.
            0x17_7850 => 0,
            0x17_7090 => {
                let [u, v, w, h] = [a0, a1, a2, a3].map(|v| v as f32);
                let (width, height) = self.size;
                let (u0, v0, u1, v1) = (u / width, v / height, (u + w) / width, (v + h) / height);
                self.sprite.uv = [(u0, v0), (u1, v0), (u0, v1), (u1, v1)];
                0
            }
            0x17_72F0 => {
                let [x, y, w, h] = [a0, a1, a3, ee.arg(4)].map(|v| v as f32);
                self.sprite.corners = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)];
                self.sprite.prio = a2;
                0
            }
            pc @ (0x17_74B0 | 0x17_7460 | 0x17_7410 | 0x17_73C0) => {
                let corner = match pc {
                    0x17_74B0 => 0,
                    0x17_7460 => 1,
                    0x17_7410 => 3,
                    _ => 2,
                };
                self.sprite.corners[corner] = (a0 as f32, a1 as f32);
                self.sprite.prio = a2;
                0
            }
            0x17_7500 => {
                self.sprite.color = gfx::color(a3, [a0, a1, a2]);
                0
            }
            0x17_76E0 => 0,
            0x17_7750 | 0x17_7790 => panic!("mélange additif ou soustractif : le portage n'en a pas"),
            0x17_6F30 => {
                self.drawn.push(std::mem::replace(&mut self.sprite, blank()));
                0
            }
            // Snd_CommandMSIN (2 : une note ; 3 : tout arrêter),
            // Snd_Strm_SePlayNum, SeCheck (aucune voix en cours), SeStop.
            0x17_F8B0 => {
                self.heard.push(Heard::Note(if a1 == 2 { a2 } else { -1 }));
                0
            }
            0x18_1990 => {
                self.heard.push(Heard::Voice(a0 as u32));
                0
            }
            0x18_1930 => -100,
            0x18_1960 => 0,
            _ => return,
        };
        self.ee.leave(result);
    }

    fn start(&mut self, kind: usize, mode: i32, chara: i32) {
        for (at, v) in [(CHARA, chara), (TYPE, kind as i32), (MODE, mode)] {
            self.ee.set_u8(at, v as u8);
        }
        self.call(GAMES[kind].1[0], &[]);
    }

    /// Une image : la logique, puis le dessin ; vrai quand la partie est finie.
    fn frame(&mut self, kind: usize, buttons: [bool; BUTTONS]) -> bool {
        self.input.update(buttons);
        self.heard.clear();
        self.drawn.clear();
        let done = self.call(GAMES[kind].1[1], &[]) == 1;
        for proc in [AD_EFFECT_PROC, AD_CAMERA_PROC, AD_SE_PROC, GAMES[kind].1[2], AD_EFFECT_TRAN] {
            self.call(proc, &[]);
        }
        self.drawn.sort_by_key(|s| s.prio);
        done
    }
}

/// Un joueur au hasard : ○ souvent, une direction tenue un moment, les autres
/// boutons parfois. `skill` : de quoi gagner ou perdre.
struct Player {
    rng: Rng,
    skill: i32,
    direction: usize,
    left: i32,
}

impl Player {
    fn buttons(&mut self) -> [bool; BUTTONS] {
        let mut b = [false; BUTTONS];
        self.left -= 1;
        if self.left <= 0 {
            self.direction = [Button::Up, Button::Down, Button::Left, Button::Right, Button::Start][(self.rng.next() % 5) as usize] as usize;
            self.left = self.rng.next() % 20 + 1;
        }
        b[self.direction] = true;
        b[Button::Circle as usize] = self.rng.next() % 10 < self.skill;
        for other in [Button::Cross, Button::Square, Button::Triangle] {
            b[other as usize] = self.rng.next() % 40 == 0;
        }
        b
    }
}

/// Les dessins qui se voient : le jeu écarte avant de dessiner ceux qui n'ont
/// pas de surface ou sortent de l'écran.
fn visible(mut sprites: Vec<Sprite>) -> Vec<Sprite> {
    sprites.retain(|s| {
        let span = |v: [f32; 4], end: f32| {
            let (min, max) = (v.into_iter().fold(f32::MAX, f32::min), v.into_iter().fold(f32::MIN, f32::max));
            min < max && min < end && max > 0.0
        };
        s.color[3] > 0.0 && span(s.corners.map(|c| c.0), SCREEN.0) && span(s.corners.map(|c| c.1), SCREEN.1)
    });
    sprites
}

/// Le même dessin, à une nuance près : l'original oublie de donner la teinte
/// des dessins faits par la caméra (AD_GpCameraTran) et prend ce qui traîne
/// sur la pile, 0x7F ou 0x80. Le portage garde 0x7F.
fn same(a: &Sprite, b: &Sprite) -> bool {
    let near = a.color.iter().zip(&b.color).all(|(a, b)| (a - b).abs() < 0.01);
    near && *a == Sprite { color: a.color, ..b.clone() }
}

fn describe(s: Option<&Sprite>, textures: &[Texture]) -> String {
    let Some(s) = s else { return "rien".to_string() };
    let (name, (w, h)) = (0..textures.len()).find(|&k| s.texture == Some(texture_id(k))).map_or(("uni", (1.0, 1.0)), |k| (textures[k].name, textures[k].size));
    format!("{name} prio {} place {:?} source {:?} {:?} couleur {:?}", s.prio, s.corners, (s.uv[0].0 * w, s.uv[0].1 * h), (s.uv[3].0 * w, s.uv[3].1 * h), s.color)
}

/// De quoi finir n'importe quelle partie, en images.
const LIMIT: u32 = 20_000;

/// Joue une partie des deux côtés ; rend le nombre d'images, le résultat et
/// les premiers écarts.
fn compare(iso: &Arc<Iso>, original: &mut Original, kind: usize, mode: i32, chara: i32, seed: u64) -> (u32, bool, Vec<String>) {
    let mut sys = Sys::new(iso.clone(), Audio::silent(), seed, Settings::default());
    original.rng = Rng::new(seed);
    (sys.chara, sys.kind) = (chara, kind as i32);
    let mut game: Box<dyn Minigame> = match kind {
        0 => Box::new(mogura::Mogura::start(mode)),
        1 => Box::new(run::Run::start(mode)),
        2 => Box::new(card::Cards::start(mode, &mut sys)),
        3 => Box::new(catch::Catch::start(mode)),
        _ => Box::new(bat::Bat::start(mode)),
    };
    original.start(kind, mode, chara);
    let mut gfx = Gfx::default();
    let textures = original.textures.clone();
    for (k, t) in textures.iter().enumerate() {
        gfx.add_texture(t.name, texture_id(k), t.size.0 as u32, t.size.1 as u32);
    }
    let mut player = Player { rng: Rng::new(seed + 77), skill: (seed % 5) as i32 + 1, direction: 0, left: 0 };
    let mut gaps = Vec::new();
    for frame in 0..LIMIT {
        let mut buttons = player.buttons();
        // Une partie sur deux, un joueur qui sait gagner.
        if let Some(moves) = game.expert().filter(|_| seed.is_multiple_of(2)) {
            buttons = [false; BUTTONS];
            moves.into_iter().for_each(|b| buttons[b as usize] = true);
        }
        sys.heard.clear();
        sys.input.update(buttons);
        let done = game.step(&mut sys);
        sys.end_frame();
        game.draw(&mut gfx, &sys);
        sys.effects.draw(&mut gfx, &sys.camera);
        let drawn = visible(gfx.take());
        let theirs = original.frame(kind, buttons);
        original.drawn = visible(std::mem::take(&mut original.drawn));
        // Les sons d'une même image partent ensemble : leur ordre ne compte pas.
        sys.heard.sort();
        original.heard.sort();
        if sys.heard != original.heard {
            gaps.push(format!("image {frame} : sons {:?}, original {:?}", sys.heard, original.heard));
        }
        if drawn.len() != original.drawn.len() || !drawn.iter().zip(&original.drawn).all(|(a, b)| same(a, b)) {
            let k = drawn.iter().zip(&original.drawn).position(|(a, b)| !same(a, b)).unwrap_or(drawn.len().min(original.drawn.len()));
            gaps.push(format!("image {frame} : dessin {k} sur {} et {}\n    portage  {}\n    original {}", drawn.len(), original.drawn.len(), describe(drawn.get(k), &textures), describe(original.drawn.get(k), &textures)));
        }
        if done != theirs {
            gaps.push(format!("image {frame} : fini {done}, original {theirs}"));
        }
        if done || theirs || gaps.len() >= 4 {
            let result = (original.ee.u8(RESULT) == 1, i32::from(original.ee.u8(POINTS)));
            if gaps.is_empty() && (sys.won != result.0 || (mode == 1 && sys.points != result.1)) {
                gaps.push(format!("résultat {:?}, original {result:?}", (sys.won, sys.points)));
            }
            return (frame, sys.won, gaps);
        }
    }
    gaps.push("partie sans fin".to_string());
    (LIMIT, sys.won, gaps)
}

/// Des parties d'un mini-jeu, dans un mode ; rend le compte rendu, et vrai si
/// tout est comme l'original.
fn play(iso: &Arc<Iso>, textures: &[Texture], kind: usize, mode: i32, seeds: u64) -> (String, bool) {
    let (mut report, mut same, mut frames, mut won) = (String::new(), true, 0, 0);
    for seed in 1..=seeds {
        let mut original = Original::new(iso, textures, seed);
        let (n, win, gaps) = compare(iso, &mut original, kind, mode, (seed % 5) as i32, seed);
        frames += n;
        won += u32::from(win);
        if !gaps.is_empty() {
            same = false;
            report += &format!("{} mode {mode} graine {seed} :\n  {}\n", GAMES[kind].0, gaps.join("\n  "));
        }
    }
    report += &format!("{} mode {mode} : {seeds} parties, {frames} images, {won} gagnées", GAMES[kind].0);
    (report, same)
}

/// Chaque mini-jeu, normal et challenge, contre l'original. BENCH_SEEDS : le
/// nombre de parties de chaque sorte.
fn bench(kind: usize) {
    let Some(iso) = Iso::for_tests().map(Arc::new) else { return };
    let seeds = std::env::var("BENCH_SEEDS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    let textures = textures(&iso);
    let modes: Vec<(String, bool)> = std::thread::scope(|s| {
        let runs = [0, 1].map(|mode| s.spawn({ let (iso, textures) = (&iso, &textures); move || play(iso, textures, kind, mode, seeds) }));
        runs.into_iter().map(|r| r.join().expect("partie")).collect()
    });
    for (report, _) in &modes {
        println!("{report}");
    }
    assert!(modes.iter().all(|m| m.1), "des écarts avec l'original");
}

/// Les sinus et les cosinus du portage sont ceux des tables du jeu.
#[test]
fn trig_like_the_original() {
    let Some(iso) = Iso::for_tests() else { return };
    let game = Original::new(&iso, &[], 1);
    let gaps = (0..3600).filter(|&k| {
        let table = |at: u32| f32::from_bits(game.ee.u32(at + 4 * k));
        let degrees = (k as f32 + 0.5) / 10.0;
        // Près de zéro, les derniers chiffres dépendent de la bibliothèque.
        (trig::sin(degrees) - table(0x36_6200)).abs() > 1e-12 || (trig::cos(degrees) - table(0x36_9A40)).abs() > 1e-12
    });
    assert_eq!(gaps.count(), 0);
}

#[test]
fn mogura_like_the_original() {
    bench(0);
}

#[test]
fn run_like_the_original() {
    bench(1);
}

#[test]
fn card_like_the_original() {
    bench(2);
}

#[test]
fn catch_like_the_original() {
    bench(3);
}

#[test]
fn bat_like_the_original() {
    bench(4);
}
