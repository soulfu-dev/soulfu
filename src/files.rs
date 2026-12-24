// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! C style file handles for the save game and export code, addressed by small integers.

use crate::mem::{Ptr, Text};
use crate::Game;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};

pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;
/// Returned by [`Files::get`] at the end of a file.
pub const EOF: i32 = -1;

#[derive(Default)]
pub struct Files {
    open: Vec<Option<File>>,
}

impl Files {
    fn at(&mut self, file: u32) -> Option<&mut File> {
        self.open.get_mut((file as usize).checked_sub(1)?)?.as_mut()
    }

    /// Reads one byte.
    pub fn get(&mut self, file: u32) -> i32 {
        let mut byte = [0];
        match self.at(file).map(|f| f.read(&mut byte)) {
            Some(Ok(1)) => byte[0] as i32,
            _ => EOF,
        }
    }

    pub fn put(&mut self, byte: u8, file: u32) {
        if let Some(f) = self.at(file) {
            let _ = f.write_all(&[byte]);
        }
    }

    /// Writes text, one byte per character.
    pub fn write_str(&mut self, file: u32, text: &str) {
        let bytes: Vec<u8> = text.chars().map(|c| c as u8).collect();
        if let Some(f) = self.at(file) {
            let _ = f.write_all(&bytes);
        }
    }

    pub fn seek(&mut self, file: u32, offset: i32, origin: i32) {
        let to = match origin {
            SEEK_SET => SeekFrom::Start(offset.max(0) as u64),
            SEEK_CUR => SeekFrom::Current(offset as i64),
            _ => SeekFrom::End(offset as i64),
        };
        if let Some(f) = self.at(file) {
            let _ = f.seek(to);
        }
    }

    pub fn tell(&mut self, file: u32) -> i32 {
        self.at(file).and_then(|f| f.stream_position().ok()).map_or(-1, |p| p as i32)
    }

    pub fn close(&mut self, file: u32) {
        if let Some(slot) = (file as usize).checked_sub(1).and_then(|i| self.open.get_mut(i)) {
            *slot = None;
        }
    }
}

impl Game {
    /// Opens a file and returns its handle, or 0 if that fails.
    pub fn fopen(&mut self, name: impl Text, mode: &str) -> u32 {
        let path = String::from_utf8_lossy(name.bytes(&self.mem)).into_owned();
        let opened = match mode.as_bytes()[0] {
            b'r' => File::open(path),
            b'w' => File::create(path),
            _ => File::options().append(true).create(true).open(path),
        };
        let Ok(file) = opened else { return 0 };
        let slot = match self.files.open.iter().position(Option::is_none) {
            Some(slot) => slot,
            None => {
                self.files.open.push(None);
                self.files.open.len() - 1
            }
        };
        self.files.open[slot] = Some(file);
        slot as u32 + 1
    }

    /// Reads `count` items of `size` bytes into memory and returns how many were complete.
    pub fn fread(&mut self, to: Ptr, size: u32, count: u32, file: u32) -> u32 {
        let buffer = self.mem.slice_mut(to, size * count);
        let mut done = 0;
        if let Some(f) = self.files.at(file) {
            while done < buffer.len() {
                match f.read(&mut buffer[done..]) {
                    Ok(n) if n > 0 => done += n,
                    _ => break,
                }
            }
        }
        done as u32 / size.max(1)
    }

    pub fn fwrite(&mut self, from: Ptr, size: u32, count: u32, file: u32) {
        let bytes = self.mem.slice(from, size * count);
        if let Some(f) = self.files.at(file) {
            let _ = f.write_all(bytes);
        }
    }
}
