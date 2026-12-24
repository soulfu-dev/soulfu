// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! Builds datafile.sdf from the loose files in the datadir and language folders.

use crate::prelude::*;
use std::path::{Path, PathBuf};

/// Kinds of files that go in the archive.  Compiled scripts and languages are made from others...
const FILE_TYPES: [(&str, u8); 11] = [
    ("TXT", SDF_FILE_IS_TXT),
    ("JPG", SDF_FILE_IS_JPG),
    ("OGG", SDF_FILE_IS_OGG),
    ("SRF", SDF_FILE_IS_SRF),
    ("MUS", SDF_FILE_IS_MUS as u8),
    ("DAT", SDF_FILE_IS_DAT),
    ("SRC", SDF_FILE_IS_SRC),
    ("PCX", SDF_FILE_IS_PCX),
    ("DDD", SDF_FILE_IS_DDD),
    ("LAN", SDF_FILE_IS_LAN),
    ("RUN", SDF_FILE_IS_RUN),
];

/// Lines end with a zero in the archive, and there are no tabs.
fn convert_text(text: &[u8]) -> Vec<u8> {
    let mut converted: Vec<u8> = text
        .iter()
        .filter(|c| **c != b'\r')
        .map(|c| match c {
            b'\t' => b' ',
            b'\n' => 0,
            c => *c,
        })
        .collect();
    if converted.last() != Some(&0) {
        converted.push(0);
    }
    converted
}

/// Languages have a table of where each line starts, after the number of lines.  Like the text
/// after the last line break, the last line is usually empty...
fn convert_language(text: &[u8]) -> Vec<u8> {
    let text = convert_text(text);
    let starts: Vec<usize> =
        std::iter::once(0).chain((0..text.len()).filter(|i| text[*i] == 0).map(|i| i + 1)).collect();
    let header = (starts.len() + 1) * 4;
    let mut converted = (starts.len() as u32).to_be_bytes().to_vec();
    converted.extend(starts.iter().flat_map(|start| ((header + start) as u32).to_be_bytes()));
    converted.extend(text);
    converted
}

fn list_folder(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let error = |e| format!("{}: {e}", folder.display());
    let entries = std::fs::read_dir(folder).map_err(error)?;
    let mut files = entries.map(|entry| Ok(entry.map_err(error)?.path())).collect::<Result<Vec<_>, String>>()?;
    files.sort();
    Ok(files)
}

impl Game {
    /// Compiles the scripts and writes everything to a new archive...
    pub fn build_archive(&mut self, data: &Path, languages: &Path, archive: &str) -> Result<(), String> {
        let files = list_folder(data)?.into_iter().map(|path| (path, false));
        let languages = list_folder(languages)?.into_iter().map(|path| (path, true));
        let files: Vec<_> = files.chain(languages).collect();

        // Leave room for the compiled scripts
        self.sdf_create(0);
        self.datafile.sdf_extra_files = files.len() as i32 * 2;
        if !self.sdf_allocate() {
            return Err("sdf_allocate() failed".into());
        }
        for (path, is_language) in files {
            let part = |part: Option<&std::ffi::OsStr>| part.unwrap_or_default().to_string_lossy().to_ascii_uppercase();
            let extension = part(path.extension());
            let filetype = match FILE_TYPES.iter().find(|(name, _)| *name == extension) {
                Some(_) if is_language => SDF_FILE_IS_LAN,
                Some((_, filetype)) if ![{ SDF_FILE_IS_LAN }, { SDF_FILE_IS_RUN }].contains(filetype) => *filetype,
                // Leftovers of the old build tools
                _ => continue,
            };
            let mut contents = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if is_language {
                contents = convert_language(&contents);
            } else if ["TXT", "SRC"].contains(&extension.as_str()) {
                contents = convert_text(&contents);
            }
            let mut name = part(path.file_stem());
            name.truncate(8);
            let stack = self.mem.enter();
            let name_ptr = self.mem.alloca(16);
            self.mem.set_str(name_ptr, &name);
            let added = self.sdf_add_decoded(name_ptr, filetype, &contents);
            self.mem.leave(stack);
            if !added {
                return Err(format!("{}: no room", path.display()));
            }
        }
        self.datafile.sdf_is_loaded = 1;
        self.datafile.sdf_can_save = 1;

        // Each script needs to know the functions of all others before it can be compiled
        self.get_mainbuffer();
        if !(self.src_define_setup()
            && self.src_compile_archive(SRC_HEADERIZE as _)
            && self.src_compile_archive(SRC_COMPILERIZE as _))
        {
            return Err("some scripts have errors, see the log".into());
        }
        self.sdf_flag_clear(SDF_FLAG_WAS_UPDATED);
        self.sort_index();
        let stack = self.mem.enter();
        let path = self.mem.alloca(archive.len() as u32 + 1);
        self.mem.fill(path, 0, archive.len() as u32 + 1);
        self.mem.slice_mut(path, archive.len() as u32).copy_from_slice(archive.as_bytes());
        let saved = self.sdf_save(path);
        self.mem.leave(stack);
        if !saved {
            return Err(format!("{archive} couldn't be written"));
        }
        Ok(())
    }

    /// Puts the files in alphabetical order...
    fn sort_index(&mut self) {
        let count = self.datafile.sdf_num_files as u32;
        let start = self.datafile.sdf_index;
        let mut entries: Vec<(String, [u8; 16], Ptr)> = (0..count)
            .map(|i| {
                let index = start + (i << 4);
                let entry: [u8; 16] = self.mem.slice(index, 16).try_into().unwrap();
                let name: String = entry[8..].iter().take_while(|c| **c != 0).map(|c| *c as char).collect();
                let extension =
                    FILE_TYPES.iter().find(|(_, filetype)| *filetype == entry[4] & 15).map_or("", |(name, _)| name);
                (format!("{name}.{extension}"), entry, self.sdf_index_get_data(index))
            })
            .collect();
        entries.sort();
        for (i, (_, entry, data)) in entries.into_iter().enumerate() {
            self.mem.slice_mut(start + ((i as u32) << 4), 16).copy_from_slice(&entry);
            self.sdf_set_file_data(i as i32, data);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_lines_end_with_zero() {
        assert_eq!(convert_text(b"a\tb\r\nc"), b"a b\0c\0");
        assert_eq!(convert_text(b"a\n"), b"a\0");
    }

    #[test]
    fn languages_have_a_line_table() {
        let expected = [0, 0, 0, 3, 0, 0, 0, 16, 0, 0, 0, 18, 0, 0, 0, 20, b'A', 0, b'B', 0];
        assert_eq!(convert_language(b"A\r\nB\r\n"), expected);
    }
}
