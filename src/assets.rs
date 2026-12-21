//! The drawings and recordings, built into the program so that it is a single
//! file on every platform: one .exe, one .apk, nothing to unpack beside them.

use std::path::{Path, PathBuf};

use bevy::asset::io::embedded::EmbeddedAssetRegistry;
use bevy::prelude::*;

macro_rules! files {
    ($($file:literal),* $(,)?) => {
        &[$(($file, include_bytes!(concat!("../assets/", $file)) as &[u8])),*]
    };
}

const FILES: &[(&str, &[u8])] = files![
    "key.png",
    "menu.jpg",
    "minotaur_jump.png",
    "minotaur_kneel.png",
    "minotaur_paw.png",
    "minotaur_run.png",
    "padlock.png",
    "spool.png",
    "theseus.png",
    "theseus_stab.png",
    "walls.png",
    "sounds/chillbull.mp3",
    "sounds/collect.mp3",
    "sounds/defeat.mp3",
    "sounds/drop.mp3",
    "sounds/fall.mp3",
    "sounds/hit.mp3",
    "sounds/illbull.mp3",
    "sounds/minosmain.mp3",
    "sounds/minosmenu.mp3",
    "sounds/run.wav",
    "sounds/slam.mp3",
    "sounds/swing1.mp3",
    "sounds/swing2.mp3",
    "sounds/sword.mp3",
    "sounds/unlock.mp3",
    "sounds/victory.mp3",
    "sounds/walk.wav",
];

/// Hand every file to Bevy. Goes after the asset plugin, which owns the registry.
pub fn plugin(app: &mut App) {
    let registry = app.world().resource::<EmbeddedAssetRegistry>();
    for &(file, bytes) in FILES {
        registry.insert_asset(PathBuf::from("assets").join(file), Path::new(file), bytes);
    }
}

/// Where Bevy finds a file of the assets folder, e.g. `sounds/hit.mp3`.
pub fn path(file: &str) -> String {
    format!("embedded://{file}")
}

#[cfg(test)]
pub fn bytes(file: &str) -> &'static [u8] {
    FILES.iter().find(|(name, _)| *name == file).unwrap_or_else(|| panic!("{file} is not built in")).1
}

#[cfg(test)]
mod tests {
    use crate::consts::*;
    use crate::sound::Sound;

    #[test]
    fn everything_the_game_asks_for_is_built_in() {
        let drawings = [&MINOTAUR, &PAW, &KNEEL, &JUMP, &THESEUS, &STAB, &KEY, &SPOOL, &PADLOCK].map(|kind| kind.file);
        let recordings = Sound::ALL.map(|sound| sound.clip().0);
        for file in drawings.into_iter().chain([WALLS, MENU]).chain(recordings) {
            assert!(!super::bytes(file).is_empty());
        }
    }
}
