// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! The whole state of the game.

use crate::layout::{init_statics, RUN_STRING, STATICS_END};
use crate::mem::{Mem, Ptr};
use crate::platform::Platform;
use crate::prelude::*;
use std::sync::OnceLock;
use std::time::Instant;

#[derive(Default)]
pub struct Game {
    pub character: crate::character::CharacterState,
    pub common: crate::common::CommonState,
    pub compiler: crate::compiler::CompilerState,
    pub damage: crate::damage::DamageState,
    pub datafile: crate::datafile::DatafileState,
    pub ddd: crate::ddd::DddState,
    pub display: crate::display::DisplayState,
    pub engine: crate::engine::EngineState,
    pub experience: crate::experience::ExperienceState,
    pub input: crate::input::InputState,
    pub item: crate::item::ItemState,
    pub map: crate::map::MapState,
    pub message: crate::message::MessageState,
    pub network: crate::network::NetworkState,
    pub object: crate::object::ObjectState,
    pub random: crate::random::RandomState,
    pub render: crate::render::RenderState,
    pub room: crate::room::RoomState,
    pub script: crate::script::ScriptState,
    pub sound: crate::sound::SoundState,
    pub tool: crate::tool::ToolState,
    pub water: crate::water::WaterState,
    pub skybox: crate::skybox::SkyboxState,
    pub files: Files,
    pub platform: Platform,
    /// State of the C library style random number generator.
    pub rand_state: u32,
    pub mem: Mem,
}

impl Default for Mem {
    /// The game's memory, with all global arrays in place.
    fn default() -> Self {
        let mut mem = Mem::new(STATICS_END);
        init_statics(&mut mem);
        mem
    }
}

/// Milliseconds since the game started.
pub fn ticks() -> u32 {
    if playtest::active() {
        return playtest::ticks();
    }
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u32
}

// Math on 32 bit floats goes through 64 bit functions, like it did in C.

pub fn sin(x: f32) -> f32 {
    (x as f64).sin() as f32
}

pub fn cos(x: f32) -> f32 {
    (x as f64).cos() as f32
}

pub fn sqrt(x: f32) -> f32 {
    (x as f64).sqrt() as f32
}

pub fn atan(x: f32) -> f32 {
    (x as f64).atan() as f32
}

pub fn atan2(y: f32, x: f32) -> f32 {
    (y as f64).atan2(x as f64) as f32
}

/// Address of a character's data.
pub fn character_ptr(i: u32) -> Ptr {
    MAIN_CHARACTER_DATA + i * CHARACTER_SIZE as u32
}

/// Address of a particle's data.
pub fn particle_ptr(i: u32) -> Ptr {
    MAIN_PARTICLE_DATA + i * PARTICLE_SIZE as u32
}

/// Address of a window's data.
pub fn window_ptr(i: u32) -> Ptr {
    MAIN_WINDOW_DATA + i * WINDOW_SIZE as u32
}

/// Address of one of the strings that scripts can use.
pub fn run_string(i: u32) -> Ptr {
    RUN_STRING + i * MAX_STRING_SIZE as u32
}

/// The string that GetName() and random names end up in.
pub const NAME_STRING: Ptr = RUN_STRING + (MAX_STRING as u32 - 2) * MAX_STRING_SIZE as u32;
/// The string that's shown at the bottom of the screen in developer builds.
pub const DEBUG_STRING: Ptr = RUN_STRING + (MAX_STRING as u32 - 1) * MAX_STRING_SIZE as u32;
