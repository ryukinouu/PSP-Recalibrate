//! The app without its window: which memory sticks there are, how PSP-Recalibrate is set up on
//! one, and the changes the user asks for. The window's commands (commands.rs) call into this.
//!
//! On the stick:
//!
//! | Path | What |
//! |---|---|
//! | `SEPLUGINS/recalibrate/recalibrate.prx` | the plugin |
//! | `SEPLUGINS/recalibrate/settings.txt` | its settings, made by the calibration app |
//! | `PSP/GAME/Recalibrate/EBOOT.PBP` | the calibration app |
//! | a line in `SEPLUGINS/PLUGINS.TXT` (ARK-4) or `seplugins/game.txt` (PRO, ME) | the plugin switched on |

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::changes::{self, Changes};
use crate::cli::Args;
use crate::payload::{Payload, APP_FOLDER};
use crate::plugins::{self, OurLine, Place, Style, PLUGIN_FILE};
use crate::settings_file::{self, Tuning};
use crate::stick::{self, Stick};

/// What the settings file is called, beside the plugin.
const SETTINGS_FILE: &str = "settings.txt";
/// The files the plugin's folder may hold: the plugin, its settings, the calibration app's copy
/// of the settings before it last saved them, and a settings file it was writing.
const PLUGIN_FOLDER_FILES: [&str; 4] = [PLUGIN_FILE, SETTINGS_FILE, "settings.bak", "settings.new"];

struct Inner {
    payload: Payload,
    /// The one folder to use as the stick (`--stick`); then no drive is looked for.
    fixed: Option<PathBuf>,
    /// Folders the user opened as memory sticks while the app runs.
    folders: Mutex<Vec<PathBuf>>,
    /// One change at a time.
    working: Mutex<()>,
}

#[derive(Clone)]
pub struct Core(Arc<Inner>);

/// A file of PSP-Recalibrate's on the stick, compared with the one this program has.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FileState {
    Missing,
    /// The same as this program's.
    Current,
    /// Another version (older or newer).
    Different,
}

/// Where things are on this stick, as paths inside it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Paths {
    pub plugin: String,
    pub settings: String,
    pub app: String,
    /// The list a new line goes into.
    pub list: String,
}

/// How PSP-Recalibrate is set up on a stick.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub plugin: FileState,
    pub app: FileState,
    /// The kind of plugin list the stick's firmware reads, and whether that is only a guess.
    pub style: Style,
    pub style_unsure: bool,
    /// The plugin's lines in the stick's lists.
    pub lines: Vec<OurLine>,
    /// Whether the plugin runs in games, and on the home screen.
    pub games: bool,
    pub home: bool,
    pub settings: settings_file::View,
    pub paths: Paths,
}

impl Core {
    pub fn new(args: Args, payload: Payload) -> Core {
        Core(Arc::new(Inner { payload, fixed: args.stick, folders: Mutex::new(Vec::new()), working: Mutex::new(()) }))
    }

    /// Whether this program can install the PSP's files.
    pub fn can_install(&self) -> bool {
        self.0.payload.present()
    }

    /// The memory sticks there are now: drives that are one, then the folders the user opened.
    pub fn sticks(&self) -> Vec<Stick> {
        if let Some(folder) = &self.0.fixed {
            return vec![stick::describe(folder, true)];
        }
        let mut found: Vec<Stick> = stick::drives().iter().map(|root| stick::describe(root, false)).collect();
        for folder in self.0.folders.lock().unwrap().iter() {
            if stick::looks_like_one(folder) {
                found.push(stick::describe(folder, true));
            }
        }
        found
    }

    /// Opens a folder as a memory stick (an emulator's, a backup).
    pub fn add_folder(&self, folder: &Path) -> Result<Stick, String> {
        if !stick::looks_like_one(folder) {
            return Err(format!("{} has no PSP folder in it, so it is not a memory stick.", folder.display()));
        }
        let mut folders = self.0.folders.lock().unwrap();
        if !folders.iter().any(|known| stick::same_root(&known.to_string_lossy(), &folder.to_string_lossy())) {
            folders.push(folder.to_path_buf());
        }
        Ok(stick::describe(folder, true))
    }

    /// The stick named `root`, if it is one of those there are.
    fn root(&self, root: &str) -> Result<PathBuf, String> {
        self.sticks()
            .into_iter()
            .find(|stick| stick::same_root(&stick.root, root))
            .map(|stick| PathBuf::from(stick.root))
            .ok_or_else(|| "That PSP is not connected any more.".to_string())
    }

    pub fn status(&self, root: &str) -> Result<Status, String> {
        let root = self.root(root)?;
        Ok(status_of(&root, &self.0.payload))
    }

    /// Runs one change, and gives the stick's status after it.
    fn change(&self, root: &str, what: &str, work: impl FnOnce(&mut Changes) -> std::io::Result<()>) -> Result<Status, String> {
        let root = self.root(root)?;
        let _one = self.0.working.lock().unwrap();
        let mut changes = Changes::new(&root, what);
        work(&mut changes).map_err(|e| format!("The PSP's memory stick could not be changed: {e}"))?;
        Ok(status_of(&root, &self.0.payload))
    }

    /// Puts the plugin and the calibration app on the stick (or brings them up to this
    /// version), and switches the plugin on for games, and for the home screen if `home`.
    /// `style` is the kind of plugin list to use when the stick does not show which.
    pub fn install(&self, root: &str, home: bool, style: Option<Style>) -> Result<Status, String> {
        if !self.can_install() {
            return Err("This copy of PSP-Recalibrate was built without the PSP's files, so it cannot install them.".into());
        }
        let payload = self.0.payload;
        self.change(root, "install", |changes| {
            let root = changes.root().to_path_buf();
            let folder = plugins::plugin_folder(&root);
            changes.write(&stick::join(&[&folder, PLUGIN_FILE]), payload.plugin)?;
            changes.write(&stick::join(&[APP_FOLDER, "EBOOT.PBP"]), payload.app)?;
            let style = plugins::detect(&root).or(style).unwrap_or(Style::Ark);
            plugins::set(changes, style, Place::Games, true)?;
            plugins::set(changes, style, Place::Home, home)
        })
    }

    /// Switches the plugin on or off for games or the home screen.
    pub fn set_place(&self, root: &str, place: Place, on: bool, style: Option<Style>) -> Result<Status, String> {
        self.change(root, if on { "switch on" } else { "switch off" }, |changes| {
            let style = plugins::detect(changes.root()).or(style).unwrap_or(Style::Ark);
            plugins::set(changes, style, place, on)
        })
    }

    /// Switches every line of the plugin off: the stick is left as it would be without it.
    pub fn turn_off(&self, root: &str) -> Result<Status, String> {
        self.change(root, "turn off", plugins::all_off)
    }

    /// Takes PSP-Recalibrate off the stick: its lines, the plugin with its settings, and the
    /// calibration app. Each file is copied to the computer first.
    pub fn remove(&self, root: &str) -> Result<Status, String> {
        self.change(root, "remove", |changes| {
            plugins::remove_all(changes)?;
            let folder = plugins::plugin_folder(changes.root());
            for name in PLUGIN_FOLDER_FILES {
                changes.remove(&stick::join(&[&folder, name]))?;
            }
            changes.remove_empty_folder(&folder);
            changes.remove(&stick::join(&[APP_FOLDER, "EBOOT.PBP"]))?;
            changes.remove_empty_folder(APP_FOLDER);
            Ok(())
        })
    }

    /// Changes how much correction is used, keeping what was measured.
    pub fn save_tuning(&self, root: &str, tuning: Tuning) -> Result<Status, String> {
        if !tuning.valid() {
            return Err("Those values are outside what the plugin takes.".into());
        }
        let root_path = self.root(root)?;
        let rel = settings_rel(&root_path);
        let Ok(mut calibration) = settings_file::parse(&std::fs::read(stick::find(&root_path, &rel)).unwrap_or_default()) else {
            return Err("There is no calibration to change: calibrate the stick on the PSP first.".into());
        };
        calibration.tuning = tuning;
        let text = settings_file::format(&calibration);
        self.change(root, "settings", |changes| changes.write(&rel, text.as_bytes()))
    }
}

fn settings_rel(root: &Path) -> String {
    stick::join(&[&plugins::plugin_folder(root), SETTINGS_FILE])
}

fn compare(root: &Path, rel: &str, ours: &[u8]) -> FileState {
    match std::fs::read(stick::find(root, rel)) {
        Err(_) => FileState::Missing,
        Ok(bytes) if bytes == ours => FileState::Current,
        Ok(_) => FileState::Different,
    }
}

pub fn status_of(root: &Path, payload: &Payload) -> Status {
    let folder = plugins::plugin_folder(root);
    let plugin = stick::join(&[&folder, PLUGIN_FILE]);
    let app = stick::join(&[APP_FOLDER, "EBOOT.PBP"]);
    let settings = settings_rel(root);
    let detected = plugins::detect(root);
    let style = detected.unwrap_or(Style::Ark);
    let lines = plugins::ours(root);
    let list = match style {
        Style::Ark => stick::join(&[&plugins::folder_name(root), "PLUGINS.TXT"]),
        Style::Classic => stick::join(&[&plugins::folder_name(root), "game.txt"]),
    };
    Status {
        plugin: compare(root, &plugin, payload.plugin),
        app: compare(root, &app, payload.app),
        style,
        style_unsure: detected.is_none(),
        games: plugins::runs(&lines, Place::Games),
        home: plugins::runs(&lines, Place::Home),
        lines,
        settings: settings_file::View::of(std::fs::read(stick::find(root, &settings)).ok().as_deref()),
        paths: Paths { plugin, settings, app, list },
    }
}

/// Where the copies of changed files are kept, as a path to show.
pub fn backups() -> PathBuf {
    changes::backups_dir()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings_file::View;
    use crate::testkit::{isolate, put, stick, GOLDEN_SETTINGS, GOLDEN_SETTINGS_V1};

    const PAYLOAD: Payload = Payload { plugin: b"\x7fELF the plugin", app: b"\0PBP the app" };

    fn core_on(root: &Path) -> (Core, String) {
        isolate();
        (Core::new(Args { stick: Some(root.to_path_buf()), offscreen: false }, PAYLOAD), root.to_string_lossy().into_owned())
    }

    #[test]
    fn installs_switches_and_removes_leaving_the_rest_of_the_stick_as_it_was() {
        let root = stick("core-install");
        let list = "game, ms0:/SEPLUGINS/cwcheat.prx, on\r\nvsh, ms0:/SEPLUGINS/cxmb.prx, off\r\n";
        put(&root, "SEPLUGINS/PLUGINS.TXT", list.as_bytes());
        put(&root, "PSP/GAME/Other/EBOOT.PBP", b"another app");
        let (core, at) = core_on(&root);

        let before = core.status(&at).unwrap();
        assert_eq!((before.plugin, before.app, before.games, before.home), (FileState::Missing, FileState::Missing, false, false));
        assert_eq!((before.style, before.style_unsure), (Style::Ark, false));
        assert_eq!(before.settings, View::Missing);
        assert_eq!(before.paths.plugin, "SEPLUGINS/recalibrate/recalibrate.prx");
        assert_eq!(before.paths.settings, "SEPLUGINS/recalibrate/settings.txt");

        let after = core.install(&at, false, None).unwrap();
        assert_eq!((after.plugin, after.app, after.games, after.home), (FileState::Current, FileState::Current, true, false));
        assert_eq!(std::fs::read(root.join("SEPLUGINS/recalibrate/recalibrate.prx")).unwrap(), PAYLOAD.plugin);
        assert_eq!(std::fs::read(root.join("PSP/GAME/Recalibrate/EBOOT.PBP")).unwrap(), PAYLOAD.app);
        assert_eq!(
            std::fs::read_to_string(root.join("SEPLUGINS/PLUGINS.TXT")).unwrap(),
            format!("{list}game, ms0:/SEPLUGINS/recalibrate/recalibrate.prx, on\r\n")
        );

        // The home screen, on and off; then everything off.
        assert!(core.set_place(&at, Place::Home, true, None).unwrap().home);
        let off = core.set_place(&at, Place::Home, false, None).unwrap();
        assert!(off.games && !off.home);
        let off = core.turn_off(&at).unwrap();
        assert!(!off.games && !off.home && off.lines.len() == 2 && off.plugin == FileState::Current);

        // An older plugin on the stick is told apart, and an install brings it up to date.
        put(&root, "SEPLUGINS/recalibrate/recalibrate.prx", b"\x7fELF older");
        assert_eq!(core.status(&at).unwrap().plugin, FileState::Different);
        assert_eq!(core.install(&at, true, None).unwrap().plugin, FileState::Current);
        assert!(core.status(&at).unwrap().home);

        // The calibration, made on the PSP; and gone again with the rest.
        put(&root, "SEPLUGINS/recalibrate/settings.txt", GOLDEN_SETTINGS.as_bytes());
        put(&root, "SEPLUGINS/recalibrate/settings.bak", b"the one before");
        assert!(matches!(core.status(&at).unwrap().settings, View::Ok { .. }));
        let gone = core.remove(&at).unwrap();
        assert_eq!((gone.plugin, gone.app, gone.lines.len()), (FileState::Missing, FileState::Missing, 0));
        assert!(!root.join("SEPLUGINS/recalibrate").exists() && !root.join("PSP/GAME/Recalibrate").exists());
        assert_eq!(std::fs::read_to_string(root.join("SEPLUGINS/PLUGINS.TXT")).unwrap(), list);
        assert!(root.join("PSP/GAME/Other/EBOOT.PBP").is_file());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_tuning_is_changed_and_the_measurement_kept() {
        let root = stick("core-tuning");
        let (core, at) = core_on(&root);
        let tuning = Tuning { deadzone: 14, strength: 80, reach: 90, smoothing: 2, recenter: false, release: false };
        assert!(core.save_tuning(&at, tuning).is_err(), "nothing to change before a calibration");

        put(&root, "SEPLUGINS/recalibrate/settings.txt", GOLDEN_SETTINGS.as_bytes());
        let saved = core.save_tuning(&at, tuning).unwrap();
        let View::Ok { calibration } = saved.settings else { panic!("{:?}", saved.settings) };
        assert_eq!(calibration.tuning, tuning);
        assert_eq!((calibration.center_x, calibration.max_y, calibration.date.as_str()), (132, 249, "2026-12-10 09:30"));
        assert!(calibration.stuck[2].is_some() && calibration.zone[2] == 4);
        let text = std::fs::read_to_string(root.join("SEPLUGINS/recalibrate/settings.txt")).unwrap();
        let want = GOLDEN_SETTINGS
            .replace("deadzone = 3", "deadzone = 14")
            .replace("strength = 100", "strength = 80")
            .replace("reach = 95", "reach = 90")
            .replace("smoothing = 1", "smoothing = 2")
            .replace("release = on", "release = off")
            .replace("recenter = on", "recenter = off");
        assert_eq!(text, want);
        assert!(core.save_tuning(&at, Tuning { deadzone: 60, ..tuning }).is_err());

        // A calibration by version 0.1.0 stays in its format, which that version's plugin reads.
        put(&root, "SEPLUGINS/recalibrate/settings.txt", GOLDEN_SETTINGS_V1.as_bytes());
        core.save_tuning(&at, tuning).unwrap();
        let text = std::fs::read_to_string(root.join("SEPLUGINS/recalibrate/settings.txt")).unwrap();
        let want = GOLDEN_SETTINGS_V1
            .replace("deadzone = 9", "deadzone = 14")
            .replace("strength = 100", "strength = 80")
            .replace("reach = 95", "reach = 90")
            .replace("smoothing = 1", "smoothing = 2")
            .replace("recenter = on", "recenter = off");
        assert_eq!(text, want);

        put(&root, "SEPLUGINS/recalibrate/settings.txt", b"format = 1\ncenter_x = 300\n");
        assert!(matches!(core.status(&at).unwrap().settings, View::Bad { .. }));
        assert!(core.save_tuning(&at, tuning).is_err(), "a damaged file is not built on");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_stick_without_lists_gets_the_kind_asked_for() {
        let root = stick("core-classic");
        std::fs::remove_dir(root.join("PSP/SAVEDATA/ARK_01234")).unwrap();
        let (core, at) = core_on(&root);
        let before = core.status(&at).unwrap();
        assert!(before.style_unsure);
        let after = core.install(&at, false, Some(Style::Classic)).unwrap();
        assert_eq!((after.style, after.style_unsure, after.games), (Style::Classic, false, true));
        assert_eq!(std::fs::read_to_string(root.join("SEPLUGINS/game.txt")).unwrap(), "ms0:/SEPLUGINS/recalibrate/recalibrate.prx 1\r\n");
        assert!(!root.join("SEPLUGINS/vsh.txt").exists(), "nothing is added for the home screen");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_stick_that_is_gone_or_a_build_without_files_is_refused() {
        let root = stick("core-gone");
        let (core, _) = core_on(&root);
        assert!(core.status("Q:\\").is_err());
        let empty = Core::new(Args { stick: Some(root.clone()), offscreen: false }, Payload { plugin: b"", app: b"" });
        assert!(!empty.can_install());
        assert!(empty.install(&root.to_string_lossy(), false, None).is_err());
        assert!(!root.join("SEPLUGINS/recalibrate").exists());
        assert!(core.add_folder(&root.join("ISO")).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
