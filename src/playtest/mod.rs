// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! Plays a game by itself and without a window: `soulfu --playtest <inputs> <frames>`.
//!
//! The keys, clicks and gamepads come from a text file, while the clock and the dice are the same
//! every time.  A summary of each frame goes to another file, so that two runs can be compared.
//! The tests in `tests/playtest.rs` use this.  It's only there in debug builds: everywhere else
//! [`active`] is always false, and the compiler leaves all of it out.

pub mod drawing;

use crate::platform::{Event, Gamepad, MAX_GAMEPAD};
use crate::prelude::*;
use crate::sound::Mixer;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex};

/// How long each frame takes, in milliseconds.  Not all the same, like in a real game.
const FRAME_TIMES: [u32; 5] = [16, 17, 17, 16, 33];
/// How often the sound card asks for more, in milliseconds.
const SOUND_TIME: u32 = 46;
const SOUND_SAMPLES: usize = 2048;

enum Input {
    Event(Event),
    PadButton { pad: usize, button: u32, down: bool },
    PadAxis { pad: usize, axis: usize, value: f32 },
}

struct Playtest {
    inputs: VecDeque<(u32, Input)>,
    /// Where the summaries go
    frames: File,
    seed: u32,
    frame: u32,
    ticks: u32,
    /// Mouse buttons that are being held
    held: [bool; 8],
    gamepads: [Option<Gamepad>; MAX_GAMEPAD],
    mixer: Option<Arc<Mutex<Mixer>>>,
    sound_ticks: u32,
    sound: u64,
    /// The drawing functions called for this frame
    calls: u32,
    drawing: u64,
}

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static PLAYTEST: RefCell<Option<Playtest>> = const { RefCell::new(None) };
}

/// TRUE if the game is playing by itself.
#[inline]
pub fn active() -> bool {
    cfg!(debug_assertions) && ACTIVE.get()
}

fn with<T>(f: impl FnOnce(&mut Playtest) -> T) -> T {
    PLAYTEST.with_borrow_mut(|playtest| f(playtest.as_mut().expect("no playtest")))
}

/// The start of a [`hash`].
const HASH: u64 = 0xcbf29ce484222325;

/// Adds some bytes to a 64 bit FNV-1a hash.
fn hash(from: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(from, |hash, byte| (hash ^ *byte as u64).wrapping_mul(0x100000001b3))
}

/// Reads the inputs.  Each line has the number of a frame and what happens then:
///
/// - `600 key 26 1 119`: key with scancode 26 goes down, and types character 119 (0 for none)
/// - `600 key 26 0 0`: it goes up
/// - `600 move 320 200`: the pointer moves
/// - `600 button 0 1`: mouse button goes down
/// - `600 pad 1 3 1`: button 3 of gamepad 1 goes down
/// - `600 axis 1 0 -32768`: left stick of gamepad 1 goes to the left (0) or up (1)
/// - `600 end`: the window is closed
///
/// `seed 5` picks the dice.  Lines that start with # are comments.
pub fn start(inputs: &str, frames: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(inputs).map_err(|e| format!("{inputs}: {e}"))?;
    let mut playtest = Playtest {
        inputs: VecDeque::new(),
        frames: File::create(frames).map_err(|e| format!("{frames}: {e}"))?,
        seed: 1,
        frame: 0,
        ticks: 0,
        held: Default::default(),
        gamepads: Default::default(),
        mixer: None,
        sound_ticks: 0,
        sound: HASH,
        calls: 0,
        drawing: HASH,
    };
    for (i, line) in text.lines().enumerate().filter(|(_, line)| !line.is_empty() && !line.starts_with('#')) {
        playtest.read_line(line).ok_or_else(|| format!("{inputs}: line {} isn't right: {line}", i + 1))?;
    }
    // The game stops at the end, even if there's a key that would go up later
    playtest.inputs.make_contiguous().sort_by_key(|(frame, _)| *frame);
    PLAYTEST.set(Some(playtest));
    ACTIVE.set(true);
    Ok(())
}

impl Playtest {
    fn read_line(&mut self, line: &str) -> Option<()> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let number = |i: usize| words.get(i)?.parse::<i32>().ok();
        if words[0] == "seed" {
            self.seed = number(1)? as u32;
            return Some(());
        }
        let input = match *words.get(1)? {
            "key" => {
                let down = number(3)? != 0;
                let character = Some(number(4)? as u8).filter(|character| down && *character != 0);
                Input::Event(Event::Key { scancode: number(2)? as usize, down, character })
            }
            "move" => Input::Event(Event::MouseMoved { x: number(2)? as f32, y: number(3)? as f32 }),
            "button" => Input::Event(Event::MouseButton { button: number(2)? as usize, down: number(3)? != 0 }),
            "end" => Input::Event(Event::Quit),
            "pad" => Input::PadButton { pad: number(2)? as usize, button: number(3)? as u32, down: number(4)? != 0 },
            "axis" => {
                let value = number(4)? as f32 / 32768.0;
                Input::PadAxis { pad: number(2)? as usize, axis: number(3)? as usize, value }
            }
            _ => return None,
        };
        if let Input::PadButton { pad, .. } | Input::PadAxis { pad, .. } = input {
            // It's plugged in from the start
            self.gamepads.get_mut(pad)?.get_or_insert_default();
        }
        self.inputs.push_back((number(0)? as u32, input));
        Some(())
    }

    /// Does what the player does in this frame.
    fn take_events(&mut self) -> Vec<Event> {
        let mut events = vec![];
        while self.inputs.front().is_some_and(|(frame, _)| *frame <= self.frame) {
            match self.inputs.pop_front().unwrap().1 {
                Input::Event(event) => {
                    if let Event::MouseButton { button, down } = event {
                        self.held[button] = down;
                    }
                    events.push(event);
                }
                Input::PadButton { pad, button, down } => {
                    let buttons = &mut self.gamepads[pad].as_mut().unwrap().buttons;
                    // The first button is number 1
                    let bit = 2 << button;
                    *buttons = if down { *buttons | bit } else { *buttons & !bit };
                }
                Input::PadAxis { pad, axis, value } => self.gamepads[pad].as_mut().unwrap().left[axis] = value,
            }
        }
        events
    }

    /// Listens to the sound that played during the frame.
    fn listen(&mut self) {
        let Some(mixer) = &self.mixer else {
            self.sound_ticks = self.ticks;
            return;
        };
        while self.sound_ticks + SOUND_TIME <= self.ticks {
            self.sound_ticks += SOUND_TIME;
            let mut samples = [0i16; SOUND_SAMPLES];
            mixer.lock().unwrap().read(&mut samples);
            self.sound = samples.iter().fold(self.sound, |sound, sample| hash(sound, &sample.to_le_bytes()));
        }
    }
}

// ---- what the rest of the game uses instead of the real thing

pub fn take_events() -> Vec<Event> {
    with(Playtest::take_events)
}

pub fn mouse_button_down(button: usize) -> bool {
    with(|playtest| playtest.held[button])
}

pub fn gamepads() -> [Option<Gamepad>; MAX_GAMEPAD] {
    with(|playtest| playtest.gamepads)
}

pub fn open_audio(mixer: Arc<Mutex<Mixer>>) {
    with(|playtest| playtest.mixer = Some(mixer));
}

pub fn ticks() -> u32 {
    with(|playtest| playtest.ticks)
}

pub fn seed() -> u32 {
    with(|playtest| playtest.seed)
}

impl Game {
    /// Writes the summary of a frame, instead of showing it.
    pub fn playtest_frame(&mut self) {
        // Where everybody is
        let mut state = HASH;
        let characters = (0..MAX_CHARACTER as u32).filter(|i| self.object.main_character_on[*i as usize] != 0);
        let particles = (0..MAX_PARTICLE as u32).filter(|i| self.object.main_particle_on[*i as usize] != 0);
        for (i, data) in characters.map(|i| (i, character_ptr(i))).chain(particles.map(|i| (i, particle_ptr(i)))) {
            state = hash(hash(state, &i.to_le_bytes()), self.mem.slice(data, 24));
        }
        let random = self.random.next_random;
        with(|playtest| {
            let Playtest { frame, calls, drawing, sound, .. } = *playtest;
            let line = format!(
                "{frame} calls {calls} gl {drawing:016x} state {state:016x} random {random} sound {sound:016x}\n"
            );
            playtest.frames.write_all(line.as_bytes()).expect("can't write the frames");
            playtest.ticks += FRAME_TIMES[frame as usize % FRAME_TIMES.len()];
            playtest.frame += 1;
            playtest.calls = 0;
            playtest.drawing = HASH;
            playtest.listen();
        });
    }
}
