// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! The game's memory arena.
//!
//! Characters, particles, models, rooms and script variables are all raw byte records that the
//! game (and its scripts) address by offset.  Everything lives in one flat buffer and is addressed
//! with 32 bit `Ptr` values, which is also what script variables hold.  All accesses are bounds
//! checked, so a bad address is a panic instead of memory corruption.

use std::collections::{BTreeMap, HashMap};
use std::ops::{Index, IndexMut};

/// Address of a byte in the arena.
pub type Ptr = u32;
pub const NULL: Ptr = 0;

/// Room for function-local buffers (see [`Mem::enter`]).
const STACK_SIZE: u32 = 4 << 20;
const ALIGN: u32 = 16;

pub struct Mem {
    bytes: Vec<u8>,
    stack: u32,
    stack_end: u32,
    heap: BTreeMap<Ptr, u32>,
    sizes: HashMap<Ptr, u32>,
}

/// Something that can be read as a C string: a literal or an arena address.
pub trait Text {
    fn bytes<'a>(&'a self, mem: &'a Mem) -> &'a [u8];
}

impl Text for str {
    fn bytes<'a>(&'a self, _: &'a Mem) -> &'a [u8] {
        self.as_bytes()
    }
}

impl<T: Text + ?Sized> Text for &T {
    fn bytes<'a>(&'a self, mem: &'a Mem) -> &'a [u8] {
        (**self).bytes(mem)
    }
}

impl Text for String {
    fn bytes<'a>(&'a self, _: &'a Mem) -> &'a [u8] {
        self.as_bytes()
    }
}

impl Text for Ptr {
    fn bytes<'a>(&'a self, mem: &'a Mem) -> &'a [u8] {
        mem.cstr(*self)
    }
}

impl Index<Ptr> for Mem {
    type Output = u8;
    #[inline(always)]
    fn index(&self, at: Ptr) -> &u8 {
        &self.bytes[at as usize]
    }
}

impl IndexMut<Ptr> for Mem {
    #[inline(always)]
    fn index_mut(&mut self, at: Ptr) -> &mut u8 {
        &mut self.bytes[at as usize]
    }
}

macro_rules! accessors {
    ($($get:ident $set:ident $ty:ty;)*) => {$(
        #[inline(always)]
        #[allow(dead_code)]
        pub fn $get(&self, at: Ptr) -> $ty {
            const N: usize = std::mem::size_of::<$ty>();
            let at = at as usize;
            <$ty>::from_le_bytes(self.bytes[at..at + N].try_into().unwrap())
        }
        #[inline(always)]
        #[allow(dead_code)]
        pub fn $set(&mut self, at: Ptr, value: $ty) {
            const N: usize = std::mem::size_of::<$ty>();
            let at = at as usize;
            self.bytes[at..at + N].copy_from_slice(&value.to_le_bytes());
        }
    )*};
}

impl Mem {
    /// Creates an arena whose first `statics` bytes are reserved for global arrays.
    pub fn new(statics: u32) -> Self {
        let stack = (statics + ALIGN - 1) & !(ALIGN - 1);
        let stack_end = stack + STACK_SIZE;
        Mem { bytes: vec![0; stack_end as usize], stack, stack_end, heap: BTreeMap::new(), sizes: HashMap::new() }
    }

    accessors! {
        i8 set_i8 i8;
        u16 set_u16 u16;
        i16 set_i16 i16;
        u32 set_u32 u32;
        i32 set_i32 i32;
        f32 set_f32 f32;
        f64 set_f64 f64;
    }

    pub fn slice(&self, at: Ptr, len: u32) -> &[u8] {
        &self.bytes[at as usize..(at + len) as usize]
    }

    pub fn slice_mut(&mut self, at: Ptr, len: u32) -> &mut [u8] {
        &mut self.bytes[at as usize..(at + len) as usize]
    }

    /// Reads `N` consecutive floats.
    pub fn floats<const N: usize>(&self, at: Ptr) -> [f32; N] {
        std::array::from_fn(|i| self.f32(at + i as u32 * 4))
    }

    pub fn set_floats(&mut self, at: Ptr, values: &[f32]) {
        for (i, v) in values.iter().enumerate() {
            self.set_f32(at + i as u32 * 4, *v);
        }
    }

    // ---- heap

    /// Allocates zeroed memory.  Growing the arena never moves existing addresses.
    pub fn malloc(&mut self, size: u32) -> Ptr {
        let size = (size.max(1) + ALIGN - 1) & !(ALIGN - 1);
        let slot = self.heap.iter().find(|(_, free)| **free >= size).map(|(at, free)| (*at, *free));
        let at = match slot {
            Some((at, free)) => {
                self.heap.remove(&at);
                if free > size {
                    self.heap.insert(at + size, free - size);
                }
                self.bytes[at as usize..(at + size) as usize].fill(0);
                at
            }
            None => {
                let at = self.bytes.len();
                if at + size as usize > u32::MAX as usize {
                    return NULL;
                }
                self.bytes.resize(at + size as usize, 0);
                at as Ptr
            }
        };
        self.sizes.insert(at, size);
        at
    }

    pub fn free(&mut self, at: Ptr) {
        let Some(mut size) = self.sizes.remove(&at) else { return };
        let mut at = at;
        if let Some(next) = self.heap.remove(&(at + size)) {
            size += next;
        }
        if let Some((&prev, &len)) = self.heap.range(..at).next_back() {
            if prev + len == at {
                self.heap.remove(&prev);
                at = prev;
                size += len;
            }
        }
        self.heap.insert(at, size);
    }

    // ---- function-local buffers

    /// Marks the start of a function's local buffers; pass the result to [`Mem::leave`].
    pub fn enter(&self) -> u32 {
        self.stack
    }

    /// Reserves a zeroed local buffer.
    pub fn alloca(&mut self, size: u32) -> Ptr {
        let at = self.stack;
        self.stack += (size + 7) & !7;
        assert!(self.stack <= self.stack_end, "out of stack space");
        self.bytes[at as usize..self.stack as usize].fill(0);
        at
    }

    pub fn leave(&mut self, frame: u32) {
        self.stack = frame;
    }

    // ---- C string and memory helpers

    /// The bytes of a null terminated string, without the terminator.
    pub fn cstr(&self, at: Ptr) -> &[u8] {
        if at == NULL {
            return b"(null)";
        }
        let tail = &self.bytes[at as usize..];
        &tail[..tail.iter().position(|b| *b == 0).unwrap_or(tail.len())]
    }

    /// A string for logs and formatting (the game's fonts are 8 bit, so bytes map to chars 1:1).
    pub fn str(&self, at: Ptr) -> String {
        self.cstr(at).iter().map(|b| *b as char).collect()
    }

    pub fn set_str(&mut self, at: Ptr, text: &str) {
        let mut at = at;
        for c in text.chars() {
            self[at] = c as u8;
            at += 1;
        }
        self[at] = 0;
    }

    pub fn strlen(&self, at: Ptr) -> i32 {
        self.cstr(at).len() as i32
    }

    pub fn strcmp(&self, a: impl Text, b: impl Text) -> i32 {
        a.bytes(self).cmp(b.bytes(self)) as i32
    }

    pub fn strcpy(&mut self, to: Ptr, from: impl Text) {
        let text = from.bytes(self).to_vec();
        self.bytes[to as usize..to as usize + text.len()].copy_from_slice(&text);
        self[to + text.len() as u32] = 0;
    }

    pub fn strcat(&mut self, to: Ptr, from: impl Text) {
        let end = to + self.cstr(to).len() as u32;
        self.strcpy(end, from);
    }

    /// Address of the first character of `at` that is also in `accept`, or `NULL`.
    pub fn strpbrk(&self, at: Ptr, accept: impl Text) -> Ptr {
        let accept = accept.bytes(self);
        self.cstr(at).iter().position(|b| accept.contains(b)).map_or(NULL, |i| at + i as u32)
    }

    pub fn copy(&mut self, to: Ptr, from: Ptr, len: u32) {
        self.bytes.copy_within(from as usize..(from + len) as usize, to as usize);
    }

    pub fn fill(&mut self, at: Ptr, value: u8, len: u32) {
        self.bytes[at as usize..(at + len) as usize].fill(value);
    }

    /// Parses a leading integer the way `sscanf("%d")` does.
    pub fn scan_int(&self, at: Ptr) -> Option<i32> {
        let text = self.cstr(at).trim_ascii_start();
        let (negative, digits) = match text.first() {
            Some(b'-') => (true, &text[1..]),
            Some(b'+') => (false, &text[1..]),
            _ => (false, text),
        };
        let count = digits.iter().take_while(|b| b.is_ascii_digit()).count();
        if count == 0 {
            return None;
        }
        let value = digits[..count].iter().fold(0i64, |v, b| (v * 10 + (b - b'0') as i64).min(1 << 40));
        let value = if negative { -value } else { value };
        Some(value.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
    }

    /// Parses a leading number the way `sscanf("%f")` does.
    pub fn scan_float(&self, at: Ptr) -> Option<f32> {
        let text = self.cstr(at).trim_ascii_start();
        let sign = matches!(text.first(), Some(b'-' | b'+')) as usize;
        let mut end = sign;
        let mut dot = false;
        while end < text.len() && (text[end].is_ascii_digit() || (text[end] == b'.' && !dot)) {
            dot |= text[end] == b'.';
            end += 1;
        }
        std::str::from_utf8(&text[..end]).ok()?.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heap_reuses_and_merges_blocks() {
        let mut mem = Mem::new(64);
        let (a, b, c) = (mem.malloc(100), mem.malloc(100), mem.malloc(100));
        mem[b] = 7;
        mem.free(a);
        mem.free(b);
        let d = mem.malloc(200);
        assert_eq!(d, a);
        assert_eq!(mem[b], 0);
        assert!(c > d);
    }

    #[test]
    fn local_buffers_are_released() {
        let mut mem = Mem::new(64);
        let frame = mem.enter();
        let a = mem.alloca(3);
        mem.set_str(a, "ab");
        mem.leave(frame);
        assert_eq!(mem.alloca(3), a);
        assert_eq!(mem[a], 0);
    }

    #[test]
    fn strings_and_numbers() {
        let mut mem = Mem::new(256);
        mem.set_str(32, "  -12abc");
        assert_eq!(mem.scan_int(32), Some(-12));
        mem.set_str(32, "3.25F");
        assert_eq!(mem.scan_float(32), Some(3.25));
        mem.set_str(32, "WINDOW.X");
        assert_eq!(mem.strpbrk(32, "."), 38);
        assert_eq!(mem.strcmp(32u32, "WINDOW.X"), 0);
        assert!(mem.strcmp("A", "B") < 0);
        mem.strcat(32, "YZ");
        assert_eq!(mem.str(32), "WINDOW.XYZ");
        mem.set_f32(65, 1.5);
        assert_eq!(mem.f32(65), 1.5);
    }
}
