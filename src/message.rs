// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MESSAGE_MAX: u8 = 16; // Maximum number of messages

pub struct MessageState {
    /// The most recent message
    pub message_read: u8,
    /// The next message to fill in
    pub message_write: u8,
    pub sanitize_file: Ptr,
    pub sanitize_token: [Ptr; 256],
    pub sanitize_count: i32,
    pub message_size: u16,
    pub qbert: [u8; 5],
}

impl Default for MessageState {
    fn default() -> Self {
        Self {
            message_read: 0,
            message_write: 0,
            sanitize_file: NULL,
            sanitize_token: [NULL; 256],
            sanitize_count: 0,
            message_size: 42,
            qbert: *b"@#$&\0",
        }
    }
}

impl Game {
    /// This function clears out the message buffer
    pub fn message_reset(&mut self) {
        self.message.message_read = 0;
        while self.message.message_read < MESSAGE_MAX {
            self.mem[MESSAGE_BUFFER + self.message.message_read as u32 * 128] = 0;
            self.message.message_read += 1;
        }
        self.message.message_read = 0;
        self.message.message_write = 0;
    }

    /// This function reads the badwords file...
    pub fn message_setup(&mut self) {
        if self.message.sanitize_file == NULL {
            self.message.sanitize_file = self.sdf_find_filetype("BADWORDS", SDF_FILE_IS_TXT);
            if self.message.sanitize_file != NULL {
                self.message.sanitize_file = self.sdf_index_get_data(self.message.sanitize_file);
                if let Some(t1) = self.mem.scan_int(self.message.sanitize_file) {
                    self.message.sanitize_count = t1;
                }
                while self.mem[self.message.sanitize_file] != 0 {
                    self.message.sanitize_file += 1;
                }
                self.message.sanitize_file += 1;

                let mut read = self.message.sanitize_file;
                for i in 0..self.message.sanitize_count {
                    self.message.sanitize_token[i as usize] = read;
                    read += self.mem.strlen(read) as u32;
                    read += 1;
                }
            }
        }
    }

    /// This function takes a string and replaces any bad words with qbert style text...
    pub fn message_sanitize(&mut self, message_text: Ptr) {
        // Go through each letter of the message string...
        let mut read: i32 = 0;
        let mut letter = self.mem[message_text + read as u32];
        while letter != 0 {
            // Go through all tokens in the sanitize file looking for matches...
            let mut token: i32 = 0;
            while token < self.message.sanitize_count {
                // Go through this particular token, while at the same time scanning ahead in the message
                let mut read_ahead = read;
                letter = self.mem[message_text + read_ahead as u32];
                let mut token_read: i32 = 0;
                let mut token_letter = self.mem[self.message.sanitize_token[token as usize] + token_read as u32];
                let mut last_token_letter: u8 = 0;
                let mut match_: u8 = 0;
                let mut keep_going = true;
                while keep_going {
                    if token_letter == 0 || letter == 0 {
                        // We're at the end of the token or the message...
                        if token_letter == 0 {
                            // Looks like we matched a token...
                            match_ = 1;
                        }
                        keep_going = false;
                    } else {
                        // Is this letter of the message actually a letter, or is it a symbolic character?
                        if letter.is_ascii_uppercase() {
                            letter = letter - b'A' + b'a';
                        }
                        if letter.is_ascii_lowercase() {
                            // The message letter is actually a letter...  Does it match the current letter of the token?
                            if letter == token_letter {
                                // Yup...  That means we can proceed to the next letter of the token...
                                token_read += 1;
                                last_token_letter = token_letter;
                                token_letter =
                                    self.mem[self.message.sanitize_token[token as usize] + token_read as u32];
                            } else {
                                // Nope...  Well does it match the last token letter?
                                if letter == last_token_letter {
                                    // Yes it does...  That means we might have something like DDDAAARRRNNN...
                                } else {
                                    // Doesn't match the last one either...  That means it's not a match...
                                    keep_going = false;
                                }
                            }
                        }
                        read_ahead += 1;
                        letter = self.mem[message_text + read_ahead as u32];
                    }
                }
                token += 1;
                if match_ != 0 {
                    letter = self.random_number();
                    while read_ahead > read {
                        read_ahead -= 1;
                        if (self.mem[message_text + read_ahead as u32] >= b'A'
                            && self.mem[message_text + read_ahead as u32] <= b'Z')
                            || (self.mem[message_text + read_ahead as u32] >= b'a'
                                && self.mem[message_text + read_ahead as u32] <= b'z')
                        {
                            self.mem[message_text + read_ahead as u32] = self.message.qbert[(letter & 3) as usize];
                            letter += 1;
                            match_ = self.random_number();
                            if match_ > 192 {
                                letter += 1;
                            }
                        }
                    }
                    token = self.message.sanitize_count;
                }
            }

            read += 1;
            letter = self.mem[message_text + read as u32];
        }
    }

    /// This function adds a message to the message buffer
    pub fn message_add(&mut self, message_text: Ptr, speaker_name: Ptr, sanitize: bool) {
        // Sanitize the message, if it's flagged as needing it...
        if sanitize {
            self.message_sanitize(message_text);
        }

        // Copy the message into the message_buffer
        let mut write: i32 = 0;
        let mut c: u8;
        if speaker_name != NULL {
            c = self.mem[speaker_name];
            while write < 16 && c != 0 {
                self.mem[MESSAGE_BUFFER + self.message.message_write as u32 * 128 + write as u32] = c;
                write += 1;
                c = self.mem[speaker_name + write as u32];
            }
            self.mem[MESSAGE_BUFFER + self.message.message_write as u32 * 128 + write as u32] = b':';
            write += 1;
            self.mem[MESSAGE_BUFFER + self.message.message_write as u32 * 128 + write as u32] = b' ';
            write += 1;
        }

        // Now copy in the message...
        let mut read: i32 = 0;
        c = self.mem[message_text];
        while c != 0 {
            while write < self.message.message_size as i32 - 1 && c != 0 {
                self.mem[MESSAGE_BUFFER + self.message.message_write as u32 * 128 + write as u32] = c;
                write += 1;
                read += 1;
                c = self.mem[message_text + read as u32];
            }
            self.mem[MESSAGE_BUFFER + self.message.message_write as u32 * 128 + write as u32] = 0;
            self.message.message_read = self.message.message_write;
            self.message.message_write = (self.message.message_write + 1) & (MESSAGE_MAX - 1);

            if c != 0 {
                // Need to use multiple lines...  Back track up to 10 letters...
                c = 0;
                while self.mem[message_text + read as u32] != b' ' && c < 10 {
                    read -= 1;
                    c += 1;
                }
                if self.mem[message_text + read as u32] == b' ' {
                    self.mem[MESSAGE_BUFFER + self.message.message_read as u32 * 128 + (write as u32 - c as u32)] = 0;
                    read += 1;
                } else {
                    read += c as i32;
                    while self.mem[message_text + read as u32] == b' ' {
                        read += 1;
                    }
                }
                c = self.mem[message_text + read as u32];

                // Then indent the new line by 5 letters...
                write = 0;
                while write < 5 {
                    self.mem[MESSAGE_BUFFER + self.message.message_write as u32 * 128 + write as u32] = b' ';
                    write += 1;
                }
            }
        }
        self.mem[MESSAGE_BUFFER + self.message.message_write as u32 * 128 + write as u32] = 0;
    }
}
