//! What the game wants to hear. The game only says so here; audio.rs listens
//! and plays it, so the rules can run (and be tested) without a sound card.

use std::collections::HashSet;

use bevy::prelude::Resource;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    MenuMusic, // loops on the menu
    MainMusic, // loops in the labyrinth
    Walk,      // loops while Theseus walks
    Run,       // loops while the minotaur moves
    Chillbull, // the minotaur lows: stopping, or taking aim
    Illbull,   // the minotaur is hurt
    Swing1,    // a thrust, turn about with Swing2
    Swing2,
    Sword,   // the thrust lands...
    Hit,     // ...and bites
    Fall,    // the minotaur trips on the thread
    Drop,    // he dies and the key falls
    Collect, // Theseus picks the key up
    Slam,    // the gate locks behind him
    Unlock,  // the key opens the padlock
    Victory, // ...and he is out
    Defeat,  // the minotaur gets Theseus
}

impl Sound {
    pub const ALL: [Sound; 17] = [
        Sound::MenuMusic,
        Sound::MainMusic,
        Sound::Walk,
        Sound::Run,
        Sound::Chillbull,
        Sound::Illbull,
        Sound::Swing1,
        Sound::Swing2,
        Sound::Sword,
        Sound::Hit,
        Sound::Fall,
        Sound::Drop,
        Sound::Collect,
        Sound::Slam,
        Sound::Unlock,
        Sound::Victory,
        Sound::Defeat,
    ];

    /// The ones that loop, kept running with [`Mixer::set_loop`].
    pub const LOOPS: [Sound; 4] = [Sound::MenuMusic, Sound::MainMusic, Sound::Walk, Sound::Run];

    /// The recording, and how loud it plays. Most of them fill the whole range
    /// already, so going much above 1 would distort.
    pub fn clip(self) -> (&'static str, f32) {
        match self {
            Sound::MenuMusic => ("sounds/minosmenu.mp3", 0.5),
            Sound::MainMusic => ("sounds/minosmain.mp3", 0.5),
            // These two are wav because mp3 pads its start with silence, which
            // would stutter every time round a short loop.
            Sound::Walk => ("sounds/walk.wav", 0.5),
            Sound::Run => ("sounds/run.wav", 0.6),
            Sound::Chillbull => ("sounds/chillbull.mp3", 0.5),
            Sound::Illbull => ("sounds/illbull.mp3", 0.6),
            Sound::Swing1 => ("sounds/swing1.mp3", 0.5),
            Sound::Swing2 => ("sounds/swing2.mp3", 0.5),
            Sound::Sword => ("sounds/sword.mp3", 0.6),
            Sound::Hit => ("sounds/hit.mp3", 0.8),
            Sound::Fall => ("sounds/fall.mp3", 1.0),
            Sound::Drop => ("sounds/drop.mp3", 1.2),
            Sound::Collect => ("sounds/collect.mp3", 1.2),
            Sound::Slam => ("sounds/slam.mp3", 0.9),
            Sound::Unlock => ("sounds/unlock.mp3", 1.2),
            Sound::Victory => ("sounds/victory.mp3", 0.8),
            Sound::Defeat => ("sounds/defeat.mp3", 0.8),
        }
    }
}

/// One sound played once: a handle to stop it, or to ask whether it's over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Voice(u64);

/// A sound waiting to be played.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub voice: Voice,
    pub sound: Sound,
    pub volume: f32,
    /// Seconds from now until it starts.
    pub delay: f32,
}

/// What a looping sound should be doing right now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loop {
    pub on: bool,
    pub volume: f32,
    /// Seconds it takes to fade out once it's off.
    pub fade: f32,
}

#[derive(Resource, Default)]
pub struct Mixer {
    next: u64,
    /// Asked for since audio.rs last looked.
    pub queue: Vec<Play>,
    /// Voices to fade out over this many seconds, and stop.
    pub stops: Vec<(Voice, f32)>,
    /// Cut short everything that was already playing or waiting.
    pub cut_one_shots: bool,
    /// Voices playing or about to. audio.rs takes them out as they end.
    pub live: HashSet<Voice>,
    /// The looping sounds, in the order of [`Sound::LOOPS`].
    pub loops: [Loop; 4],
}

impl Mixer {
    /// Start a sound, now or after a delay.
    pub fn play(&mut self, sound: Sound, volume: f32, delay: f32) -> Voice {
        self.next += 1;
        let voice = Voice(self.next);
        self.queue.push(Play { voice, sound, volume, delay });
        self.live.insert(voice);
        voice
    }

    /// Fade a voice out and stop it; one that hasn't started yet never will.
    pub fn stop(&mut self, voice: Option<Voice>, fade: f32) {
        if let Some(voice) = voice
            && self.live.remove(&voice)
        {
            self.queue.retain(|p| p.voice != voice);
            self.stops.push((voice, fade));
        }
    }

    /// Has this voice ended, or been stopped? (No voice at all has.)
    pub fn done(&self, voice: Option<Voice>) -> bool {
        voice.is_none_or(|v| !self.live.contains(&v))
    }

    /// Keep a loop running while `on` is true, at this volume. Called every frame.
    pub fn set_loop(&mut self, sound: Sound, on: bool, volume: f32, fade: f32) {
        let slot = Sound::LOOPS.iter().position(|&s| s == sound).expect("not a looping sound");
        self.loops[slot] = Loop { on, volume, fade };
    }

    /// Cut short whatever was played once: jingles and sounds still waiting to start.
    pub fn stop_one_shots(&mut self) {
        self.queue.clear();
        self.stops.clear();
        self.live.clear();
        self.cut_one_shots = true;
    }
}
