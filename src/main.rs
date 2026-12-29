//! Les mini-jeux de « Game ni Natta yo! Dokuro-chan » (PS2) : portage PC non
//! officiel.
//!
//! L'ISO originale du joueur est lue au lancement (images, sons, voix,
//! musique) ; la logique du mini-jeu et de son moteur, réécrite en Rust
//! d'après l'exécutable (SLPM_661.86), tourne à 60 images par seconde sur
//! l'écran de la PS2 (640 × 448, affiché en 4:3).

#![windows_subsystem = "windows"]

mod adv;
mod album;
mod audio;
mod backlog;
mod bat;
#[cfg(test)]
mod bench;
mod bread;
mod card;
mod catch;
mod cglib;
mod data;
mod dialog;
mod engine;
mod font;
mod game;
mod gfx;
mod mainmenu;
mod map;
mod mcs;
mod mini;
mod minigame;
mod mogura;
mod movie;
mod options;
mod original;
mod readmode;
mod record;
mod pointer;
mod render;
mod result;
mod rumble;
mod run;
mod savedata;
mod scene;
mod shake;
mod stcm2;
mod story;
mod sys;
mod title;
mod trig;

use std::sync::Arc;

use miniquad::{EventHandler, KeyCode, KeyMods, MouseButton, conf, window};
use port_kit::clock::Pace;
use port_kit::pad::{Buttons, Pads};
use port_kit::save::Save;
use port_kit::snapshot::Snapshot;
use port_kit::window::{Fullscreen, stay_awake, to_screen, viewport};

use audio::Audio;
use engine::{BUTTONS, Button, SCREEN};
use game::Game;
use original::Iso;
use render::Renderer;

/// Le titre d'origine, à la barre de la fenêtre.
const TITLE: &str = "ゲームになったよ！ ドクロちゃん ～健康診断大作戦～";
/// Le titre des messages au joueur.
const NAME: &str = "Game ni Natta yo! Dokuro-chan";
/// Le dossier et le fichier de la sauvegarde.
const FOLDER: &str = "Game ni Natta yo! Dokuro-chan Kenkou Shindan Daisakusen";
const FILE: &str = "save.json";
/// Une image du jeu (60 Hz).
const FRAME: f64 = 1.0 / 60.0;
/// Le pointeur se cache après ce temps sans bouger la souris (secondes).
const CURSOR_IDLE: f64 = 3.0;
/// L'écran de la PS2 est affiché en 4:3.
const ASPECT: f32 = 4.0 / 3.0;

/// Un point de l'écran (x, y).
type Point = (f32, f32);

struct App {
    renderer: Renderer,
    game: Game,
    save: Save,
    pads: Pads,
    pad: Buttons,
    /// Les moteurs des manettes tels qu'envoyés : le petit, le gros.
    motors: (bool, u8),
    /// Touches du clavier tenues, en boutons de la PS2.
    keys: [bool; BUTTONS],
    /// Le bouton droit de la souris (×) ; un clic gauche à traiter (○ ou
    /// le choix d'un portrait).
    right: bool,
    /// La molette, à traiter : un cran vers le haut, vers le bas.
    wheel: (bool, bool),
    click: Option<(f32, f32)>,
    /// Où la souris vient d'aller (points de l'écran), à traiter.
    hover: Option<(f32, f32)>,
    /// Où est la souris (points de l'écran), et quand a-t-elle servi pour
    /// la dernière fois (−∞ : le clavier ou la manette ont repris la main).
    pointer: (f32, f32),
    moved: f64,
    pace: Pace,
    fullscreen: Fullscreen,
    /// Le mode de test (variables DOKURO_*).
    test: Option<Snapshot>,
}

impl App {
    fn new(iso: Arc<Iso>, save: Save, test: Option<Snapshot>, fullscreen: Fullscreen) -> App {
        let audio = if test.is_some() { Audio::silent() } else { Audio::new() };
        let mut renderer = Renderer::new(SCREEN);
        let seed = if test.is_some() { 1 } else { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) };
        // Les vidéos du démarrage, sauf en test (DOKURO_BOOT les garde).
        let boot = test.is_none() || std::env::var_os("DOKURO_BOOT").is_some();
        let game = Game::new(iso, audio, &mut renderer, seed, record::Record::read(&save), boot);
        // Sur l'écran du jeu, la flèche du système laisse place au pointeur
        // du portage (Game::draw_pointer).
        window::show_mouse(false);
        App { renderer, game, save, pads: Pads::new(), pad: Buttons::default(), motors: (false, 0), keys: [false; BUTTONS], right: false, wheel: (false, false), click: None, hover: None, pointer: (0.0, 0.0), moved: f64::NEG_INFINITY, pace: Pace::new(), fullscreen, test }
    }

    /// Les boutons de la PS2 tenus : manettes, clavier, souris.
    fn buttons(&mut self) -> [bool; BUTTONS] {
        let pad = Buttons::merged(&self.pads.poll());
        let old = self.pad;
        self.pad = pad;
        if pad != old {
            self.moved = f64::NEG_INFINITY;
        }
        if pad.quit() {
            window::order_quit();
        }
        let mut b = self.keys;
        let mut hold = |button: Button, on: bool| b[button as usize] |= on;
        hold(Button::Circle, pad.a);
        hold(Button::Cross, pad.b || self.right);
        hold(Button::Square, pad.x);
        hold(Button::Triangle, pad.y);
        hold(Button::L1, pad.l1);
        hold(Button::R1, pad.r1);
        hold(Button::L2, pad.l2);
        hold(Button::R2, pad.r2);
        hold(Button::Start, pad.start);
        hold(Button::Up, pad.up);
        hold(Button::Down, pad.down);
        hold(Button::Left, pad.left);
        hold(Button::Right, pad.right);
        b
    }

    /// Les boutons, le clic et la souris des commandes d'un test : un bouton
    /// (circle, cross, square, triangle, up, down, left, right, l1, r1, l2,
    /// r2, start, ctrl, auto), « mouse@x,y » déplace la souris, « click@x,y »
    /// clique (points de l'écran).
    fn commands(commands: &[String]) -> ([bool; BUTTONS], Option<Point>, Option<Point>) {
        let mut b = [false; BUTTONS];
        let (mut click, mut hover) = (None, None);
        for command in commands {
            if let Some((what, at)) = command.split_once('@') {
                let at = at.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
                if what == "click" {
                    click = at;
                } else {
                    hover = at;
                }
                continue;
            }
            let button = match command.as_str() {
                "circle" => Button::Circle,
                "cross" => Button::Cross,
                "square" => Button::Square,
                "triangle" => Button::Triangle,
                "up" => Button::Up,
                "down" => Button::Down,
                "left" => Button::Left,
                "l1" => Button::L1,
                "r1" => Button::R1,
                "l2" => Button::L2,
                "r2" => Button::R2,
                "start" => Button::Start,
                "ctrl" => Button::Slide,
                "auto" => Button::Auto,
                _ => Button::Right,
            };
            b[button as usize] = true;
        }
        (b, click, hover)
    }

    fn key_button(key: KeyCode) -> Option<Button> {
        Some(match key {
            KeyCode::Enter | KeyCode::KpEnter | KeyCode::Z => Button::Circle,
            KeyCode::Escape => Button::Menu,
            KeyCode::Backspace | KeyCode::X => Button::Cross,
            KeyCode::C => Button::Square,
            KeyCode::V => Button::Triangle,
            KeyCode::Q => Button::L1,
            KeyCode::W => Button::R1,
            KeyCode::A => Button::Auto,
            KeyCode::S => Button::R2,
            KeyCode::Up => Button::Up,
            KeyCode::Down => Button::Down,
            KeyCode::Left => Button::Left,
            KeyCode::Right => Button::Right,
            KeyCode::Space => Button::Jump,
            KeyCode::LeftControl | KeyCode::RightControl => Button::Slide,
            _ => return None,
        })
    }
}

impl EventHandler for App {
    fn update(&mut self) {
        if let Some(test) = &mut self.test {
            let (b, click, hover) = App::commands(&test.step());
            self.game.step(b, click, hover);
            return;
        }
        stay_awake();
        let now = miniquad::date::now();
        let buttons = self.buttons();
        for _ in 0..self.pace.frames(FRAME) {
            // Un cran de molette : un appui, le temps d'une image.
            let mut b = buttons;
            let (up, down) = std::mem::take(&mut self.wheel);
            b[Button::WheelUp as usize] |= up;
            b[Button::WheelDown as usize] |= down;
            self.game.step(b, self.click.take(), self.hover.take());
        }
        if let Some(record) = self.game.take_record() {
            record.write(&mut self.save);
        }
        let motors = self.game.sys.rumble.motors();
        if motors != self.motors {
            self.pads.rumble_all(motors.0, motors.1);
            self.motors = motors;
        }
        // Le pointeur ne se montre que si la souris sert : il se cache dès
        // qu'une touche ou la manette reprend la main, ou après quelques
        // secondes sans bouger.
        self.game.pointer = (now - self.moved < CURSOR_IDLE).then_some(self.pointer);
    }

    fn draw(&mut self) {
        self.game.gfx.upload(&mut self.renderer);
        self.renderer.begin(viewport(ASPECT));
        self.game.draw();
        self.game.gfx.render(&mut self.renderer);
        self.renderer.finish();
        self.renderer.commit();
        if self.test.as_ref().is_some_and(Snapshot::shoot) {
            std::process::exit(0);
        }
    }

    /// La souris : un clic gauche pour ○ (ou le choix d'un portrait), le
    /// bouton droit pour ×.
    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        self.moved = miniquad::date::now();
        match button {
            MouseButton::Left => self.click = Some(to_screen((x, y), ASPECT, SCREEN)),
            MouseButton::Right => self.right = true,
            _ => {}
        }
    }

    fn mouse_wheel_event(&mut self, _x: f32, y: f32) {
        self.moved = miniquad::date::now();
        if y > 0.0 {
            self.wheel.0 = true;
        } else if y < 0.0 {
            self.wheel.1 = true;
        }
    }

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        self.moved = miniquad::date::now();
        self.pointer = to_screen((x, y), ASPECT, SCREEN);
        self.hover = Some(to_screen((x, y), ASPECT, SCREEN));
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, _x: f32, _y: f32) {
        if button == MouseButton::Right {
            self.right = false;
        }
    }

    /// Alt+Entrée ou F11 : fenêtre ou plein écran sans bordure. Le clavier
    /// fait aussi la manette.
    fn key_down_event(&mut self, key: KeyCode, mods: KeyMods, repeat: bool) {
        if repeat {
            return;
        }
        self.moved = f64::NEG_INFINITY;
        if self.fullscreen.key(key, mods) {
            self.save.set_borderless(self.fullscreen.on());
            return;
        }
        if let Some(b) = App::key_button(key) {
            self.keys[b as usize] = true;
            // Espace est aussi START (hors de la course, où il saute).
            if key == KeyCode::Space {
                self.keys[Button::Start as usize] = true;
            }
        }
    }

    fn key_up_event(&mut self, key: KeyCode, _mods: KeyMods) {
        if let Some(b) = App::key_button(key) {
            self.keys[b as usize] = false;
            if key == KeyCode::Space {
                self.keys[Button::Start as usize] = false;
            }
        }
    }
}

fn main() {
    let mut save = Save::load(FOLDER, FILE);
    let test = Snapshot::from_env("DOKURO");
    if test.is_some() {
        save = save.detached();
    } else {
        port_kit::crash::report(NAME, env!("CARGO_PKG_VERSION"), &save);
    }
    let Some(iso) = port_kit::original::open(NAME, "iso", &mut save, Iso::load).map(Arc::new) else { return };
    let conf = conf::Conf {
        window_title: TITLE.to_string(),
        window_width: 960,
        window_height: 720,
        window_resizable: true,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    };
    let fullscreen = test.is_none() && save.borderless();
    port_kit::window::start(conf, fullscreen, move |fullscreen| Box::new(App::new(iso, save, test, fullscreen)));
}
