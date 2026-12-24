// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const SRC_REQUEST_ENTRY: u8 = 0; // Used for mega_find...  Return pointer to function header
pub const SRC_REQUEST_OFFSET: u8 = 1; // Tells us where a CallFunction should take us
pub const SRC_REQUEST_ARGUMENTS: u8 = 2; // Return pointer to a function's argument/returncode string
pub const SRC_REQUEST_FILESTART: u8 = 3; // Return pointer to the start of the function's run file data
pub const OPCODE_EQUALS: u8 = 0;
pub const OPCODE_ADD: u8 = 1;
pub const OPCODE_SUBTRACT: u8 = 2;
pub const OPCODE_MULTIPLY: u8 = 3;
pub const OPCODE_DIVIDE: u8 = 4;
pub const OPCODE_INCREMENT: u8 = 5;
pub const OPCODE_DECREMENT: u8 = 6;
pub const OPCODE_ISEQUAL: u8 = 7;
pub const OPCODE_ISNOTEQUAL: u8 = 8;
pub const OPCODE_ISGREATEREQUAL: u8 = 9;
pub const OPCODE_ISLESSEREQUAL: u8 = 10;
pub const OPCODE_ISGREATER: u8 = 11;
pub const OPCODE_ISLESSER: u8 = 12;
pub const OPCODE_LOGICALAND: u8 = 13;
pub const OPCODE_LOGICALOR: u8 = 14;
pub const OPCODE_LOGICALNOT: u8 = 15;
pub const OPCODE_NEGATE: u8 = 16;
pub const OPCODE_BITWISEAND: u8 = 19;
pub const OPCODE_BITWISEOR: u8 = 20;
pub const OPCODE_BITWISELEFT: u8 = 21;
pub const OPCODE_BITWISERIGHT: u8 = 22;
pub const OPCODE_MODULUS: u8 = 23;
pub const OPCODE_LOCALMESSAGE: u8 = 24;
pub const OPCODE_LOGMESSAGE: u8 = 25;
pub const OPCODE_FINDSELF: u8 = 26;
pub const OPCODE_SYSTEMSET: u8 = 27;
pub const OPCODE_SYSTEMGET: u8 = 28;
pub const OPCODE_DEBUGMESSAGE: u8 = 29;
pub const OPCODE_TOFLOAT: u8 = 30;
pub const OPCODE_TOINT: u8 = 31;
pub const OPCODE_F_EQUALS: u8 = 32;
pub const OPCODE_F_ADD: u8 = 33;
pub const OPCODE_F_SUBTRACT: u8 = 34;
pub const OPCODE_F_MULTIPLY: u8 = 35;
pub const OPCODE_F_DIVIDE: u8 = 36;
pub const OPCODE_F_INCREMENT: u8 = 37;
pub const OPCODE_F_DECREMENT: u8 = 38;
pub const OPCODE_F_ISEQUAL: u8 = 39;
pub const OPCODE_F_ISNOTEQUAL: u8 = 40;
pub const OPCODE_F_ISGREATEREQUAL: u8 = 41;
pub const OPCODE_F_ISLESSEREQUAL: u8 = 42;
pub const OPCODE_F_ISGREATER: u8 = 43;
pub const OPCODE_F_ISLESSER: u8 = 44;
pub const OPCODE_F_LOGICALAND: u8 = 45;
pub const OPCODE_F_LOGICALOR: u8 = 46;
pub const OPCODE_F_LOGICALNOT: u8 = 47;
pub const OPCODE_F_NEGATE: u8 = 48;
pub const OPCODE_STRING: u8 = 49;
pub const OPCODE_STRINGGETNUMBER: u8 = 50;
pub const OPCODE_STRINGCLEAR: u8 = 51;
pub const OPCODE_STRINGCLEARALL: u8 = 52;
pub const OPCODE_STRINGAPPEND: u8 = 53;
pub const OPCODE_STRINGCOMPARE: u8 = 54;
pub const OPCODE_STRINGLENGTH: u8 = 55;
pub const OPCODE_STRINGCHOPLEFT: u8 = 56;
pub const OPCODE_STRINGCHOPRIGHT: u8 = 57;
pub const OPCODE_STRINGRANDOMNAME: u8 = 58;
pub const OPCODE_STRINGSANITIZE: u8 = 59;
pub const OPCODE_NETWORKMESSAGE: u8 = 60;
pub const OPCODE_STRINGLANGUAGE: u8 = 61;
pub const OPCODE_STRINGUPPERCASE: u8 = 62;
pub const OPCODE_STRINGAPPENDNUMBER: u8 = 63;
pub const OPCODE_CALLFUNCTION: u8 = 64;
pub const OPCODE_RETURNINT: u8 = 65;
pub const OPCODE_RETURNFLOAT: u8 = 66;
pub const OPCODE_IFFALSEJUMP: u8 = 67;
pub const OPCODE_JUMP: u8 = 68;
pub const OPCODE_SQRT: u8 = 69;
pub const OPCODE_FILEOPEN: u8 = 70;
pub const OPCODE_FILEREADBYTE: u8 = 71;
pub const OPCODE_FILEWRITEBYTE: u8 = 72;
pub const OPCODE_FILEINSERT: u8 = 73;
pub const OPCODE_SPAWN: u8 = 74;
pub const OPCODE_GOPOOF: u8 = 75;
pub const OPCODE_DISMOUNT: u8 = 76;
pub const OPCODE_ROLLDICE: u8 = 77;
pub const OPCODE_PLAYSOUND: u8 = 78;
pub const OPCODE_PLAYMEGASOUND: u8 = 79;
pub const OPCODE_DISTANCESOUND: u8 = 80;
pub const OPCODE_PLAYMUSIC: u8 = 81;
pub const OPCODE_UPDATEFILES: u8 = 82;
pub const OPCODE_SIN: u8 = 83;
pub const OPCODE_ACQUIRETARGET: u8 = 84;
pub const OPCODE_FINDPATH: u8 = 85;
pub const OPCODE_BUTTONPRESS: u8 = 86;
pub const OPCODE_AUTOAIM: u8 = 87;
pub const OPCODE_ROOMHEIGHTXY: u8 = 88;
pub const OPCODE_WINDOWBORDER: u8 = 96;
pub const OPCODE_WINDOWSTRING: u8 = 97;
pub const OPCODE_WINDOWMINILIST: u8 = 98;
pub const OPCODE_WINDOWSLIDER: u8 = 99;
pub const OPCODE_WINDOWIMAGE: u8 = 100;
pub const OPCODE_WINDOWTRACKER: u8 = 101;
pub const OPCODE_WINDOWBOOK: u8 = 102;
pub const OPCODE_WINDOWINPUT: u8 = 103;
pub const OPCODE_WINDOWEMACS: u8 = 104;
pub const OPCODE_WINDOWMEGAIMAGE: u8 = 105;
pub const OPCODE_WINDOW3DSTART: u8 = 106;
pub const OPCODE_WINDOW3DEND: u8 = 107;
pub const OPCODE_WINDOW3DPOSITION: u8 = 108;
pub const OPCODE_WINDOW3DMODEL: u8 = 109;
pub const OPCODE_MODELASSIGN: u8 = 110;
pub const OPCODE_PARTICLEBOUNCE: u8 = 111;
pub const OPCODE_WINDOWEDITKANJI: u8 = 112;
pub const OPCODE_WINDOW3DROOM: u8 = 113;
pub const OPCODE_INDEXISLOCALPLAYER: u8 = 114;
pub const OPCODE_FINDBINDING: u8 = 115;
pub const OPCODE_FINDTARGET: u8 = 116;
pub const OPCODE_FINDOWNER: u8 = 117;
pub const OPCODE_FINDINDEX: u8 = 118;
pub const OPCODE_FINDBYINDEX: u8 = 119;
pub const OPCODE_FINDWINDOW: u8 = 120;
pub const OPCODE_FINDPARTICLE: u8 = 121;
pub const OPCODE_ATTACHTOTARGET: u8 = 123;
pub const OPCODE_GETDIRECTION: u8 = 124;
pub const OPCODE_DAMAGETARGET: u8 = 125;
pub const OPCODE_EXPERIENCEFUNCTION: u8 = 126;
pub const SRC_PERMANENT: u8 = 0; // Define is permanent
pub const SRC_TEMPORARY_FILE: u8 = 1; // Define goes away when done with file
pub const SRC_TEMPORARY_FUNCTION: u8 = 2; // Define goes away when done with function
pub const SRC_MAX_TOKEN: i32 = 64; // The maximum number of pieces per line of a SRC file
pub const SRC_MAX_DEFINE: i32 = 2048; // The maximum number of defines
pub const SRC_MAX_TOKEN_SIZE: i32 = 128; // The maximum size of each piece
pub const SRC_MAX_INDENT: i32 = 256; // Allow up to 256 indentation levels...
pub const SRC_JUMP_INVALID: u8 = 0; // Marked as unused...
pub const SRC_JUMP_IF: u8 = 1; // Used when an if is found
pub const SRC_JUMP_ELSE: u8 = 2; // Used when an else is found
pub const SRC_JUMP_WHILE: u8 = 3; // Used when a while is found
pub const VAR_INVALID: u8 = b'?'; // Used a bunch
pub const VAR_INT: u8 = b'I'; // Used a bunch
pub const VAR_FLOAT: u8 = b'F'; // Used a bunch
pub const VAR_STRING: u8 = b'S'; // For property extensions only
pub const VAR_TEXT: u8 = b'T'; // For property extensions only
pub const VAR_BYTE: u8 = b'B'; // For property extensions only
pub const VAR_WORD: u8 = b'W'; // For property extensions only
pub const MAX_VARIABLE: u8 = 32; // I00 - I31, F00 - F31...

pub struct CompilerState {
    /// For figurin' out indentation jumps
    pub put_jump_offset_here: [u16; 256],
    /// For figurin' out indentation jumps
    pub while_jumps_back_to_here: [u16; 256],
    /// Not used, If, Else, While...
    pub last_jump_type_found: [u8; 256],
    /// For figurin' out the RPN order
    pub token_priority: [u8; 64],
    /// List of tokens in order...
    pub token_priority_list: [u8; 64],
    /// For figurin' out the RPN order
    pub token_is_operand: [u8; 64],
    /// For figurin' out the RPN order
    pub token_is_operator: [u8; 64],
    /// For figurin' out the RPN order
    pub token_is_function: [u8; 64],
    /// For figurin' out the RPN data
    pub token_opcode: [u8; 64],
    /// F or I or ?...
    pub token_variable_type: [u8; 64],
    /// The number of arguments to a function
    pub token_number_to_destroy: [i8; 64],
    /// For variable type conversions
    pub token_change_type: [u8; 64],
    /// For variable type conversions
    pub token_is_destroyed: [bool; 64],
    /// 'Cause string pointers are filled in during functionize...
    pub token_is_string: [bool; 64],
    /// Points to somethin' like "FII" for a function...
    pub token_arg_list: [Ptr; 64],
    /// While, If, or Else on line...
    pub line_is_a_conditional: bool,
    /// 0 is global, 1 is file, 2 is function
    pub define_temporary_level: [u8; 2048],
    /// The number of defined values...  May be higher than actual...
    pub src_num_define: i32,
    /// Current size
    pub src_buffer_used: u16,
    /// For determining RPN order/priority...
    pub token_order: u8,
    /// For compiler errors
    pub found_error: bool,
    pub last_function_returns_integer: bool,
    pub last_return_type: u8,
    /// Make sure variables are set before they're
    pub float_variable_set: [bool; 32],
    /// used in expressions... x = 0 before y = x...
    pub int_variable_set: [bool; 32],
    /// For reading -5 as negative 5 instead of minus 5
    pub next_token_may_be_negative: bool,
    pub compiler_error: bool,
}

impl Default for CompilerState {
    fn default() -> Self {
        Self {
            put_jump_offset_here: [0; 256],
            while_jumps_back_to_here: [0; 256],
            last_jump_type_found: [0; 256],
            token_priority: [0; 64],
            token_priority_list: [0; 64],
            token_is_operand: [0; 64],
            token_is_operator: [0; 64],
            token_is_function: [0; 64],
            token_opcode: [0; 64],
            token_variable_type: [0; 64],
            token_number_to_destroy: [0; 64],
            token_change_type: [0; 64],
            token_is_destroyed: [false; 64],
            token_is_string: [false; 64],
            token_arg_list: [NULL; 64],
            line_is_a_conditional: false,
            define_temporary_level: [0; 2048],
            src_num_define: 0,
            src_buffer_used: 0,
            token_order: 0,
            found_error: false,
            last_function_returns_integer: false,
            last_return_type: 0,
            float_variable_set: [false; 32],
            int_variable_set: [false; 32],
            next_token_may_be_negative: false,
            compiler_error: false,
        }
    }
}

impl Game {
    /// This function closes all of the if's and else's and while's down to the given
    /// indent level.
    pub fn src_close_jumps(&mut self, indent: u8, last_indent: u8) {
        let mut i = last_indent as i32;
        while i > indent as i32 {
            i -= 1;
            if i != 0 {
                if self.compiler.last_jump_type_found[i as usize] == SRC_JUMP_ELSE {
                    self.sdf_write_unsigned_short(
                        SRC_BUFFER + self.compiler.put_jump_offset_here[i as usize] as u32,
                        self.compiler.src_buffer_used,
                    );
                } else if self.compiler.last_jump_type_found[i as usize] == SRC_JUMP_IF {
                    // Insert implied jumps in order to skip over elses
                    let j = self.compiler.put_jump_offset_here[i as usize] as i32;
                    if self.mem.strcmp(TOKEN_BUFFER, "ELSE") == 0 && i == indent as i32 {
                        self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = OPCODE_JUMP;
                        self.compiler.src_buffer_used += 1;
                        self.sdf_write_unsigned_short(SRC_BUFFER + self.compiler.src_buffer_used as u32, 0);
                        self.compiler.put_jump_offset_here[i as usize] = self.compiler.src_buffer_used;
                        self.compiler.src_buffer_used += 2;
                        self.compiler.last_jump_type_found[i as usize] = SRC_JUMP_ELSE;
                    }
                    self.sdf_write_unsigned_short(SRC_BUFFER + j as u32, self.compiler.src_buffer_used);
                } else if self.compiler.last_jump_type_found[i as usize] == SRC_JUMP_WHILE {
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = OPCODE_JUMP;
                    self.compiler.src_buffer_used += 1;
                    self.sdf_write_unsigned_short(
                        SRC_BUFFER + self.compiler.src_buffer_used as u32,
                        self.compiler.while_jumps_back_to_here[i as usize],
                    );
                    self.compiler.src_buffer_used += 2;
                    self.sdf_write_unsigned_short(
                        SRC_BUFFER + self.compiler.put_jump_offset_here[i as usize] as u32,
                        self.compiler.src_buffer_used,
                    );
                } else {
                    self.compiler.last_jump_type_found[i as usize] = SRC_JUMP_INVALID;
                }
            }
        }
    }

    /// This function appends a return opcode to the src_buffer.  Done to make sure
    /// function calls go back to where they came from.
    pub fn src_add_return_opcode(&mut self) {
        if self.compiler.last_function_returns_integer {
            self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = 225;
            self.compiler.src_buffer_used += 1;
            self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = OPCODE_RETURNINT;
            self.compiler.src_buffer_used += 1;
        } else {
            self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = 226;
            self.compiler.src_buffer_used += 1;
            self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = OPCODE_RETURNFLOAT;
            self.compiler.src_buffer_used += 1;
        }
    }

    /// This function returns the index of the first #define that matches token.  If there
    /// aren't any matches, it returns -1.
    pub fn src_get_define(&self, token: Ptr) -> i32 {
        // Check each define...
        for i in 0..self.compiler.src_num_define {
            if self.mem.strcmp(token, DEFINE_TOKEN + i as u32 * 128) == 0 {
                return i;
            }
        }
        -1
    }

    /// This function is a helper for the RPN code.  It sets the given token to be the
    /// next most important token.
    pub fn src_set_priority(&mut self, start: i32, i: i32, end: i32, any_type: bool) {
        if i >= start
            && i <= end
            && self.compiler.token_priority[i as usize] == 0
            && self.mem[TOKEN_BUFFER + i as u32 * 128] != b','
            && (self.compiler.token_is_operand[i as usize] != 0 || any_type)
        {
            self.compiler.token_priority_list[self.compiler.token_order as usize - 1] = i as u8;
            self.compiler.token_priority[i as usize] = self.compiler.token_order;
            self.compiler.token_order += 1;
        }
    }

    /// This function looks at the tokens in token_buffer to determine the reverse polish
    /// ordering for the tokens.  Start is the first token to be examined, end is the last.
    /// If the expression is complex (as it usually is), it is cut in half at the lowest
    /// priority operator, and each half is fed back into the function recursively.  If the
    /// expression is simple enough to figure out, the priorities are assigned.
    pub fn src_find_priority(&mut self, mut start: i32, mut end: i32, change_signs: bool, first_check: bool) {
        // Just in case something weird happens...
        if end < start || !(0..SRC_MAX_TOKEN).contains(&start) || end < 0 || start >= SRC_MAX_TOKEN {
            return;
        }
        let mut i: i32;
        let mut nest_level: i32;

        // Change signs if negative...  Don't propogate through parentheses...
        if change_signs {
            nest_level = 0;
            i = start;
            while i <= end {
                if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'(' {
                    nest_level += 1;
                }
                if self.mem[TOKEN_BUFFER + i as u32 * 128] == b')' {
                    nest_level -= 1;
                }
                if nest_level == 0 {
                    if self.compiler.token_opcode[i as usize] == OPCODE_ADD {
                        self.compiler.token_opcode[i as usize] = OPCODE_SUBTRACT;
                        self.mem[TOKEN_BUFFER + i as u32 * 128] = b'-';
                    } else if self.compiler.token_opcode[i as usize] == OPCODE_SUBTRACT {
                        self.compiler.token_opcode[i as usize] = OPCODE_ADD;
                        self.mem[TOKEN_BUFFER + i as u32 * 128] = b'+';
                    }
                }
                i += 1;
            }
        }

        // Draw in ends to ignore parentheses...
        while self.mem[TOKEN_BUFFER + start as u32 * 128] == b'(' && self.mem[TOKEN_BUFFER + end as u32 * 128] == b')' {
            start += 1;
            end -= 1;
        }

        // Just in case something weird happens...
        if end < start {
            return;
        }

        // Find the lowest nest level...
        let mut our_nest_level: i32 = 0;
        nest_level = 0;
        i = start;
        while i <= end {
            // Check for nest level changes...
            if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'(' {
                nest_level += 1;
            }
            if self.mem[TOKEN_BUFFER + i as u32 * 128] == b')' {
                nest_level -= 1;
            }
            if self.mem[TOKEN_BUFFER + i as u32 * 128] != b'(' && self.mem[TOKEN_BUFFER + i as u32 * 128] != b')' {
                // Find the first useable token...
                our_nest_level = nest_level;
                i = end;
            }
            i += 1;
        }
        nest_level = 0;
        i = start;
        while i <= end {
            // Check for nest level changes...
            if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'(' {
                nest_level += 1;
            }
            if self.mem[TOKEN_BUFFER + i as u32 * 128] == b')' {
                nest_level -= 1;
            }
            if self.mem[TOKEN_BUFFER + i as u32 * 128] != b'(' && self.mem[TOKEN_BUFFER + i as u32 * 128] != b')' {
                // Only take nest levels that actually have tokens...
                if nest_level < our_nest_level {
                    our_nest_level = nest_level;
                }
            }
            i += 1;
        }

        // Search for the lowest and highest priority tokens
        let mut lowest_token: i32 = -1;
        let mut lowest_priority: i32 = 1000000;
        let mut highest_priority: i32 = -1;
        nest_level = 0;
        i = start;
        while i <= end {
            // Check for nest level changes...
            if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'(' {
                nest_level += 1;
                highest_priority = 100000; // Force a split
            }
            if self.mem[TOKEN_BUFFER + i as u32 * 128] == b')' {
                nest_level -= 1;
            } else {
                // Only handle tokens at our nest level...
                if nest_level == our_nest_level {
                    let mut priority: i32 = -1;

                    // First come increment and decrement
                    if self.compiler.token_opcode[i as usize] == OPCODE_INCREMENT
                        || self.compiler.token_opcode[i as usize] == OPCODE_DECREMENT
                    {
                        priority = 9;
                    } else {
                        // Then not and negate...
                        if self.compiler.token_opcode[i as usize] == OPCODE_LOGICALNOT
                            || self.compiler.token_opcode[i as usize] == OPCODE_NEGATE
                        {
                            priority = 8;
                        } else {
                            // Then function calls
                            if self.compiler.token_is_function[i as usize] != 0 {
                                priority = 7;
                            } else {
                                // Then multiply, divide, and modulus
                                if self.compiler.token_opcode[i as usize] == OPCODE_MULTIPLY
                                    || self.compiler.token_opcode[i as usize] == OPCODE_DIVIDE
                                    || self.compiler.token_opcode[i as usize] == OPCODE_MODULUS
                                {
                                    priority = 6;
                                } else {
                                    // Then add and subtract
                                    if self.compiler.token_opcode[i as usize] == OPCODE_ADD
                                        || self.compiler.token_opcode[i as usize] == OPCODE_SUBTRACT
                                    {
                                        priority = 5;
                                    } else {
                                        // Then bitwise operations
                                        if self.compiler.token_opcode[i as usize] >= OPCODE_BITWISEAND
                                            && self.compiler.token_opcode[i as usize] <= OPCODE_BITWISERIGHT
                                        {
                                            priority = 4;
                                        } else {
                                            // Then comparison operations
                                            if self.compiler.token_opcode[i as usize] >= OPCODE_ISEQUAL
                                                && self.compiler.token_opcode[i as usize] <= OPCODE_ISLESSER
                                            {
                                                priority = 3;
                                            } else {
                                                // Then logical operations
                                                if self.compiler.token_opcode[i as usize] == OPCODE_LOGICALAND
                                                    || self.compiler.token_opcode[i as usize] == OPCODE_LOGICALOR
                                                {
                                                    priority = 2;
                                                } else {
                                                    // Then commas
                                                    if self.mem[TOKEN_BUFFER + i as u32 * 128] == b',' {
                                                        priority = 1;
                                                    } else {
                                                        // Then equates
                                                        if self.compiler.token_opcode[i as usize] == OPCODE_EQUALS {
                                                            priority = 0;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Now remember the priority...
                    if priority > -1 {
                        if priority > highest_priority {
                            highest_priority = priority;
                        }
                        if priority < lowest_priority || (priority == 6 && lowest_priority == 6) {
                            lowest_token = i;
                            lowest_priority = priority;
                        }
                    }
                }
            }
            i += 1;
        }

        // Check for errors...
        if nest_level != 0 && first_check {
            log!("ERROR:  Line {}, Unbalanced parentheses", self.datafile.sdf_read_line_number);
            self.compiler.found_error = true;
            return;
        }

        // Now, if the expression only contains tokens of one priority, we can solve it...
        if (highest_priority == lowest_priority && lowest_priority != 7 && lowest_priority != 0 && lowest_priority != 1)
            || lowest_token == -1
        {
            // Solve the expression...
            i = start;
            while i <= end {
                if self.compiler.token_is_operator[i as usize] != 0 {
                    if self.compiler.token_opcode[i as usize] == OPCODE_INCREMENT
                        || self.compiler.token_opcode[i as usize] == OPCODE_DECREMENT
                    {
                        // Handle self
                        self.src_set_priority(start, i, end, true);

                        // Handle operand to left
                        self.src_set_priority(start, i - 1, end, false);
                    } else {
                        // Handle operand to left
                        self.src_set_priority(start, i - 1, end, false);

                        // Handle operand to right
                        self.src_set_priority(start, i + 1, end, false);

                        // Handle self
                        self.src_set_priority(start, i, end, true);
                    }
                } else if lowest_token == -1 {
                    // Handle self
                    self.src_set_priority(start, i, end, false);
                }
                i += 1;
            }
        } else {
            // Too complex, so split it in two and try again...
            if self.compiler.token_opcode[lowest_token as usize] == OPCODE_EQUALS
                || self.compiler.token_is_function[lowest_token as usize] != 0
            {
                // Right side
                self.src_find_priority(lowest_token + 1, end, false, false);

                // Middle
                self.src_set_priority(start, lowest_token, end, true);

                // Left side
                self.src_find_priority(start, lowest_token - 1, false, false);
            } else if self.compiler.token_opcode[lowest_token as usize] == OPCODE_LOGICALNOT
                || self.compiler.token_opcode[lowest_token as usize] == OPCODE_NEGATE
            {
                // Right side
                self.src_find_priority(lowest_token + 1, end, false, false);

                // Middle
                self.src_set_priority(start, lowest_token, end, true);
            } else {
                // Left side
                self.src_find_priority(start, lowest_token - 1, false, false);

                // Right side
                if self.compiler.token_opcode[lowest_token as usize] == OPCODE_SUBTRACT {
                    self.src_find_priority(lowest_token + 1, end, true, false);
                } else {
                    self.src_find_priority(lowest_token + 1, end, false, false);
                }

                // Middle
                self.src_set_priority(start, lowest_token, end, true);
            }
        }
    }

    /// This function reads the next token (like a word) in a file that has been
    /// sdf_open()'d and puts that token in buffer.  The token can't be any longer than
    /// SRC_MAX_TOKEN_SIZE.  It returns TRUE if there was a token to read, or FALSE if
    /// not.  next_token_may_be_negative is also important for reading negative numbers
    /// correctly.
    pub fn src_read_token(&mut self, buffer: Ptr) -> bool {
        // Skip any whitespace...
        while self.mem[self.datafile.sdf_read_file] == b' ' && self.datafile.sdf_read_remaining > 0 {
            self.datafile.sdf_read_remaining -= 1;
            self.datafile.sdf_read_file += 1;
        }

        // Check for a string token...
        let mut count: i32 = 0;
        if self.mem[self.datafile.sdf_read_file] == b'\'' && self.mem[self.datafile.sdf_read_file + 2] == b'\'' {
            self.mem.set_str(buffer, &format!("{}", self.mem[self.datafile.sdf_read_file + 1]));
            self.datafile.sdf_read_remaining -= 3;
            self.datafile.sdf_read_file += 3;
            count = 3;
        } else if self.mem[self.datafile.sdf_read_file] == b'"' {
            // Read the string token
            self.mem[buffer + count as u32] = b'"';
            self.datafile.sdf_read_remaining -= 1;
            self.datafile.sdf_read_file += 1;
            count += 1;
            while count < SRC_MAX_TOKEN_SIZE - 2
                && self.datafile.sdf_read_remaining > 0
                && self.mem[self.datafile.sdf_read_file] != b'"'
                && self.mem[self.datafile.sdf_read_file] != 0
            {
                self.mem[buffer + count as u32] = self.mem[self.datafile.sdf_read_file];
                self.datafile.sdf_read_remaining -= 1;
                self.datafile.sdf_read_file += 1;
                if self.mem[buffer + count as u32] == b'\\'
                    && self.mem[self.datafile.sdf_read_file] >= b'0'
                    && self.mem[self.datafile.sdf_read_file] <= b'9'
                {
                    // It's an escape sequence, so read in the value...
                    let mut value: i32 = 0;
                    while self.mem[self.datafile.sdf_read_file] >= b'0' && self.mem[self.datafile.sdf_read_file] <= b'9'
                    {
                        value = value * 10 + self.mem[self.datafile.sdf_read_file] as i32 - b'0' as i32;
                        self.datafile.sdf_read_remaining -= 1;
                        self.datafile.sdf_read_file += 1;
                    }
                    self.mem[buffer + count as u32] = value as u8;
                }
                count += 1;
            }
            self.mem[buffer + count as u32] = b'"';
            self.datafile.sdf_read_remaining -= 1;
            self.datafile.sdf_read_file += 1;
            count += 1;
            self.mem[buffer + count as u32] = 0;
            self.compiler.next_token_may_be_negative = false;
        } else {
            // Is the token alphanumeric or a special operator token???
            if (self.mem[self.datafile.sdf_read_file] >= b'A' && self.mem[self.datafile.sdf_read_file] <= b'Z')
                || (self.mem[self.datafile.sdf_read_file] >= b'a' && self.mem[self.datafile.sdf_read_file] <= b'z')
                || self.mem[self.datafile.sdf_read_file] == b'_'
                || self.mem[self.datafile.sdf_read_file] == b'.'
                || (self.mem[self.datafile.sdf_read_file] >= b'0' && self.mem[self.datafile.sdf_read_file] <= b'9')
            {
                // Read the alphanumeric token
                while count < SRC_MAX_TOKEN_SIZE - 1
                    && self.datafile.sdf_read_remaining > 0
                    && ((self.mem[self.datafile.sdf_read_file] >= b'A'
                        && self.mem[self.datafile.sdf_read_file] <= b'Z')
                        || (self.mem[self.datafile.sdf_read_file] >= b'a'
                            && self.mem[self.datafile.sdf_read_file] <= b'z')
                        || self.mem[self.datafile.sdf_read_file] == b'_'
                        || self.mem[self.datafile.sdf_read_file] == b'.'
                        || (self.mem[self.datafile.sdf_read_file] >= b'0'
                            && self.mem[self.datafile.sdf_read_file] <= b'9'))
                {
                    self.mem[buffer + count as u32] = self.mem[self.datafile.sdf_read_file];
                    self.datafile.sdf_read_remaining -= 1;
                    self.datafile.sdf_read_file += 1;
                    count += 1;
                }
                self.mem[buffer + count as u32] = 0;
                self.make_uppercase(buffer);
                self.compiler.next_token_may_be_negative = false;
            } else {
                // Read one character...
                if self.mem[self.datafile.sdf_read_file] != 0 {
                    if self.datafile.sdf_read_remaining > 0 {
                        self.mem[buffer + count as u32] = self.mem[self.datafile.sdf_read_file];
                        self.datafile.sdf_read_remaining -= 1;
                        self.datafile.sdf_read_file += 1;
                        count += 1;
                    }

                    // Do we need another?
                    if (self.mem[buffer] == b'>' && self.mem[self.datafile.sdf_read_file] == b'>')
                        || (self.mem[buffer] == b'<' && self.mem[self.datafile.sdf_read_file] == b'<')
                        || (self.mem[buffer] == b'&' && self.mem[self.datafile.sdf_read_file] == b'&')
                        || (self.mem[buffer] == b'|' && self.mem[self.datafile.sdf_read_file] == b'|')
                        || (self.mem[buffer] == b'>' && self.mem[self.datafile.sdf_read_file] == b'=')
                        || (self.mem[buffer] == b'<' && self.mem[self.datafile.sdf_read_file] == b'=')
                        || (self.mem[buffer] == b'=' && self.mem[self.datafile.sdf_read_file] == b'=')
                        || (self.mem[buffer] == b'+' && self.mem[self.datafile.sdf_read_file] == b'+')
                        || (self.mem[buffer] == b'-' && self.mem[self.datafile.sdf_read_file] == b'-')
                        || (self.mem[buffer] == b'/' && self.mem[self.datafile.sdf_read_file] == b'/')
                        || (self.mem[buffer] == b'!' && self.mem[self.datafile.sdf_read_file] == b'=')
                    {
                        self.mem[buffer + count as u32] = self.mem[self.datafile.sdf_read_file];
                        self.datafile.sdf_read_remaining -= 1;
                        self.datafile.sdf_read_file += 1;
                        count += 1;
                    }

                    // Ignore comments...
                    if self.mem[buffer] == b'/' && self.mem[buffer + 1] == b'/' {
                        return false;
                    }

                    // May need to read a whole number in...  Negative numbers...
                    if self.compiler.next_token_may_be_negative {
                        if self.mem[buffer] == b'-'
                            && self.mem[self.datafile.sdf_read_file] >= b'0'
                            && self.mem[self.datafile.sdf_read_file] <= b'9'
                        {
                            // Read the numeric token...
                            while count < SRC_MAX_TOKEN_SIZE - 1
                                && self.datafile.sdf_read_remaining > 0
                                && (self.mem[self.datafile.sdf_read_file] == b'.'
                                    || (self.mem[self.datafile.sdf_read_file] >= b'0'
                                        && self.mem[self.datafile.sdf_read_file] <= b'9'))
                            {
                                self.mem[buffer + count as u32] = self.mem[self.datafile.sdf_read_file];
                                self.datafile.sdf_read_remaining -= 1;
                                self.datafile.sdf_read_file += 1;
                                count += 1;
                            }
                            self.compiler.next_token_may_be_negative = false;
                        }
                    } else {
                        self.compiler.next_token_may_be_negative = true;
                    }
                    self.mem[buffer + count as u32] = 0;

                    // Figure out if the next one can be negative...
                    if self.mem.strcmp(buffer, ")") == 0 {
                        self.compiler.next_token_may_be_negative = false;
                    }
                    if self.mem.strcmp(buffer, "--") == 0 {
                        self.compiler.next_token_may_be_negative = false;
                    }
                    if self.mem.strcmp(buffer, "++") == 0 {
                        self.compiler.next_token_may_be_negative = false;
                    }
                    if self.mem.strcmp(buffer, "%") == 0 {
                        self.compiler.next_token_may_be_negative = false;
                    }
                }
            }
        }

        count > 0
    }

    /// This function registers a new #define'd value.  Temporary_level determines if the
    /// define is removed after a file or function is done being parsed.
    pub fn src_add_define(&mut self, mut token: Ptr, mut value: Ptr, temporary_level: u8) {
        let stack = self.mem.enter();
        let temptoken = self.mem.alloca(128); // [u8; 128]

        // Look for an unused define to use...
        self.compiler.next_token_may_be_negative = true;
        let mut define_is_new = true;
        let mut define_to_use = self.compiler.src_num_define;
        let mut i: i32 = 0;
        while i < self.compiler.src_num_define {
            // Has this one been cleared?
            if self.mem[DEFINE_TOKEN + i as u32 * 128] == 0 {
                define_to_use = i;
                define_is_new = false;
                i = self.compiler.src_num_define;
            }
            i += 1;
        }

        // Fill in the data
        if define_to_use < SRC_MAX_DEFINE {
            // Skip whitespace...
            while self.mem[token] == b' ' {
                token += 1;
            }
            while self.mem[value] == b' ' {
                value += 1;
            }

            // Copy the token...
            i = 0;
            while i < SRC_MAX_TOKEN_SIZE - 1 && self.mem[token + i as u32] != 0 {
                self.mem[DEFINE_TOKEN + define_to_use as u32 * 128 + i as u32] = self.mem[token + i as u32];
                i += 1;
            }
            self.mem[DEFINE_TOKEN + define_to_use as u32 * 128 + i as u32] = 0;
            self.compiler.define_temporary_level[define_to_use as usize] = temporary_level;

            // Now search through the value, looking for previously #defined tokens...
            let tempptr = self.datafile.sdf_read_file;
            let tempint = self.datafile.sdf_read_remaining;
            let tempnum = self.datafile.sdf_read_line_number;
            self.datafile.sdf_read_file = value;
            self.datafile.sdf_read_remaining = SRC_MAX_TOKEN_SIZE;

            i = 0;
            while self.src_read_token(temptoken) {
                let found = self.src_get_define(temptoken);
                if found > -1 {
                    // Copy the value of the old token into the new one...
                    let mut j: i32 = 0;
                    while self.mem[DEFINE_VALUE + found as u32 * 128 + j as u32] != 0 && i < SRC_MAX_TOKEN_SIZE - 1 {
                        self.mem[DEFINE_VALUE + define_to_use as u32 * 128 + i as u32] =
                            self.mem[DEFINE_VALUE + found as u32 * 128 + j as u32];
                        i += 1;
                        j += 1;
                    }
                    if i < SRC_MAX_TOKEN_SIZE - 1 {
                        self.mem[DEFINE_VALUE + define_to_use as u32 * 128 + i as u32] = b' ';
                        i += 1;
                    }
                } else {
                    // Copy the token into the new define...
                    let mut j: i32 = 0;
                    while self.mem[temptoken + j as u32] != 0 && i < SRC_MAX_TOKEN_SIZE - 1 {
                        self.mem[DEFINE_VALUE + define_to_use as u32 * 128 + i as u32] = self.mem[temptoken + j as u32];
                        i += 1;
                        j += 1;
                    }
                    if i < SRC_MAX_TOKEN_SIZE - 1 {
                        self.mem[DEFINE_VALUE + define_to_use as u32 * 128 + i as u32] = b' ';
                        i += 1;
                    }
                }
            }
            if i < SRC_MAX_TOKEN_SIZE {
                self.mem[DEFINE_VALUE + define_to_use as u32 * 128 + i as u32] = 0;
                i -= 1;
            }
            if i >= 0 && self.mem[DEFINE_VALUE + define_to_use as u32 * 128 + i as u32] == b' ' {
                self.mem[DEFINE_VALUE + define_to_use as u32 * 128 + i as u32] = 0;
            }
            self.datafile.sdf_read_line_number = tempnum;
            self.datafile.sdf_read_remaining = tempint;
            self.datafile.sdf_read_file = tempptr;

            // Increment the number of defines if we added a new one
            if define_is_new {
                self.compiler.src_num_define += 1;
            }
        } else {
            log!("ERROR:  Couldn't define {}...  Out of tokens to use...", self.mem.str(token));
            self.compiler.found_error = true;
        }
        self.mem.leave(stack);
    }

    /// This function gets rid of any defines that we don't need
    pub fn src_undefine_level(&mut self, temporary_level: u8) {
        for i in 0..self.compiler.src_num_define {
            if self.compiler.define_temporary_level[i as usize] >= temporary_level {
                self.mem[DEFINE_TOKEN + i as u32 * 128] = 0;
                self.mem[DEFINE_VALUE + i as u32 * 128] = 0;
                self.compiler.define_temporary_level[i as usize] = 0;
            }
        }
    }

    /// This function looks at "DEFINE.TXT" to see what global #define's we've got,
    /// including ID strings.  It returns TRUE if it worked okay, or FALSE if not.
    pub fn src_define_setup(&mut self) -> bool {
        self.obj_reset_property();
        self.compiler.next_token_may_be_negative = true;
        self.compiler.src_num_define = 0;
        if self.sdf_open("DEFINE.TXT") {
            log!("INFO:   Setting up the global #defines...");
            while self.sdf_read_line() {
                // Count the indentation (by 2's), and skip over any whitespace...
                let indent = self.count_indentation(self.datafile.sdf_read_file) as u8;
                self.datafile.sdf_read_file += indent as u32;
                self.datafile.sdf_read_remaining -= indent as i32;

                // Check for a #define...
                if self.mem[self.datafile.sdf_read_file] == b'#' {
                    if self.mem[self.datafile.sdf_read_file + 1] == b'd' {
                        if self.mem[self.datafile.sdf_read_file + 2] == b'e'
                            && self.mem[self.datafile.sdf_read_file + 3] == b'f'
                            && self.mem[self.datafile.sdf_read_file + 4] == b'i'
                            && self.mem[self.datafile.sdf_read_file + 5] == b'n'
                            && self.mem[self.datafile.sdf_read_file + 6] == b'e'
                        {
                            self.datafile.sdf_read_file += 7;
                            self.datafile.sdf_read_remaining -= 7;
                            if self.src_read_token(TOKEN_BUFFER) {
                                self.src_add_define(TOKEN_BUFFER, self.datafile.sdf_read_file, SRC_PERMANENT);
                            }
                        }
                    } else if self.mem[self.datafile.sdf_read_file + 1] == b'p'
                        && self.mem[self.datafile.sdf_read_file + 2] == b'r'
                        && self.mem[self.datafile.sdf_read_file + 3] == b'o'
                        && self.mem[self.datafile.sdf_read_file + 4] == b'p'
                        && self.mem[self.datafile.sdf_read_file + 5] == b'e'
                        && self.mem[self.datafile.sdf_read_file + 6] == b'r'
                    {
                        self.datafile.sdf_read_file += 7;
                        self.datafile.sdf_read_remaining -= 7;
                        if self.src_read_token(TOKEN_BUFFER) {
                            // tag
                            if self.src_read_token(TOKEN_BUFFER + 128) {
                                // type
                                if self.src_read_token(TOKEN_BUFFER + 256) {
                                    // offset
                                    self.obj_add_property(
                                        TOKEN_BUFFER,
                                        self.mem[TOKEN_BUFFER + 128],
                                        TOKEN_BUFFER + 256,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            log!("INFO:   {} of {} properties used", self.object.obj_num_property, MAX_PROPERTY);
            log!("INFO:   {} of {} defines used", self.compiler.src_num_define, SRC_MAX_DEFINE);

            return true;
        }
        log!("ERROR:  DEFINE.TXT could not be found in the database");
        false
    }

    /// This function writes the finalized opcodes for a single line of a SRC file.  The
    /// opcodes are put in the src_buffer.  Token_count is the number of RPN symbols found
    /// previously, which doesn't include tokens like '(' and ','.
    pub fn src_generate_opcodes(&mut self, token_count: i32) {
        let mut last_token_was_equals = false;
        for i in 0..token_count {
            // Write out the opcode and any extended data...
            let token = self.compiler.token_priority_list[i as usize] as i32;

            // ...But ignore else's...
            if self.mem.strcmp(TOKEN_BUFFER + token as u32 * 128, "ELSE") != 0 {
                self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] =
                    self.compiler.token_opcode[token as usize];
                self.compiler.src_buffer_used += 1;

                // Look for variables that are used before being set...
                if last_token_was_equals {
                    // Variables being set...
                    if self.compiler.token_opcode[token as usize] >= 128
                        && self.compiler.token_opcode[token as usize] < 224
                    {
                        if self.compiler.token_opcode[token as usize] & 224 == 192 {
                            // Float variable has been set...
                            self.compiler.float_variable_set
                                [(self.compiler.token_opcode[token as usize] & (MAX_VARIABLE - 1)) as usize] = true;
                        }
                        if self.compiler.token_opcode[token as usize] & 224 == 128 {
                            // Integer variable has been set...
                            self.compiler.int_variable_set
                                [(self.compiler.token_opcode[token as usize] & (MAX_VARIABLE - 1)) as usize] = true;
                        }
                    } else {
                        log!("ERROR:  Line {}, Can only set/assign variables", self.datafile.sdf_read_line_number);
                    }
                } else {
                    // Variables being used...
                    if self.compiler.token_opcode[token as usize] >= 128
                        && self.compiler.token_opcode[token as usize] < 224
                    {
                        if self.compiler.token_opcode[token as usize] & 224 == 192 {
                            if !self.compiler.float_variable_set
                                [(self.compiler.token_opcode[token as usize] & (MAX_VARIABLE - 1)) as usize]
                            {
                                // Variable has been used before being set...
                                log!(
                                    "ERROR:  Line {}, Variable F{:02} used before being set",
                                    self.datafile.sdf_read_line_number,
                                    self.compiler.token_opcode[token as usize] & (MAX_VARIABLE - 1)
                                );
                                self.compiler.found_error = true;
                            }
                        } else {
                            if !self.compiler.int_variable_set
                                [(self.compiler.token_opcode[token as usize] & (MAX_VARIABLE - 1)) as usize]
                            {
                                // Variable has been used before being set...
                                log!(
                                    "ERROR:  Line {}, Variable I{:02} used before being set",
                                    self.datafile.sdf_read_line_number,
                                    self.compiler.token_opcode[token as usize] & (MAX_VARIABLE - 1)
                                );
                                self.compiler.found_error = true;
                            }
                        }
                    }
                }
                last_token_was_equals = false;
                if self.compiler.token_opcode[token as usize] == OPCODE_EQUALS
                    || self.compiler.token_opcode[token as usize] == OPCODE_F_EQUALS
                {
                    last_token_was_equals = true;
                }

                if self.compiler.token_opcode[token as usize] == OPCODE_CALLFUNCTION {
                    self.sdf_write_unsigned_int(SRC_BUFFER + self.compiler.src_buffer_used as u32, 0);
                    self.compiler.src_buffer_used += 4;
                    self.sdf_write_unsigned_int(SRC_BUFFER + self.compiler.src_buffer_used as u32, 0);
                    self.compiler.src_buffer_used += 4;
                    self.sdf_write_unsigned_int(SRC_BUFFER + self.compiler.src_buffer_used as u32, 0);
                    self.compiler.src_buffer_used += 4;
                    self.sdf_write_unsigned_int(SRC_BUFFER + self.compiler.src_buffer_used as u32, 0);
                    self.compiler.src_buffer_used += 4;
                    self.mem.set_str(
                        SRC_BUFFER + self.compiler.src_buffer_used as u32,
                        &self.mem.str(TOKEN_BUFFER + token as u32 * 128).to_string(),
                    );
                    self.compiler.src_buffer_used += self.mem.strlen(TOKEN_BUFFER + token as u32 * 128) as u16 + 1;
                }
                if self.compiler.token_opcode[token as usize] == OPCODE_IFFALSEJUMP {
                    self.mem.set_str(
                        SRC_BUFFER + self.compiler.src_buffer_used as u32,
                        &format!("{}{}", 0 as char, 0 as char),
                    );
                    self.compiler.src_buffer_used += 2;
                }
                if self.compiler.token_opcode[token as usize] & 0xE0 == 0xA0
                    || self.compiler.token_opcode[token as usize] == 227
                {
                    // 101xxxxx...  Integer variable with dot parameter...  One byte index follows
                    // 227...  Integer numeric token....  1 byte data follows (signed)
                    let tempint = self.mem.u32(TOKEN_EXTENSION + token as u32 * 4);
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = tempint as u8;
                    self.compiler.src_buffer_used += 1;
                }
                if self.compiler.token_opcode[token as usize] == 228 {
                    // Integer numeric token...  2 byte data follows (signed)...
                    let tempint = self.mem.u32(TOKEN_EXTENSION + token as u32 * 4);
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = (tempint >> 8) as u8;
                    self.compiler.src_buffer_used += 1;
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = tempint as u8;
                    self.compiler.src_buffer_used += 1;
                }
                if self.compiler.token_opcode[token as usize] == 229
                    || self.compiler.token_opcode[token as usize] == 230
                {
                    // 229...  Integer numeric token...  4 byte data follows (signed)...
                    // 230...  Float numeric token...  4 byte data follows (signed)...
                    let mut tempint = self.mem.u32(TOKEN_EXTENSION + token as u32 * 4);
                    if self.compiler.token_is_string[token as usize] {
                        self.sdf_write_unsigned_short(
                            SRC_BUFFER + self.mem.i32(TOKEN_EXTENSION + token as u32 * 4) as u32 - 2,
                            self.compiler.src_buffer_used,
                        );
                        tempint = 0;
                    }
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = (tempint >> 24) as u8;
                    self.compiler.src_buffer_used += 1;
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = (tempint >> 16) as u8;
                    self.compiler.src_buffer_used += 1;
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = (tempint >> 8) as u8;
                    self.compiler.src_buffer_used += 1;
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = tempint as u8;
                    self.compiler.src_buffer_used += 1;
                    // !!!BAD!!!
                    // !!!BAD!!!
                    // !!!BAD!!!  Probably won't compile RUN's same on Macs...  Floats will be screwed up...  Maybe reverse bytes here...
                    // !!!BAD!!!
                    // !!!BAD!!!
                }

                // Now insert variable type conversions...
                if self.compiler.token_change_type[token as usize] == VAR_INT {
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = OPCODE_TOINT;
                    self.compiler.src_buffer_used += 1;
                }
                if self.compiler.token_change_type[token as usize] == VAR_FLOAT {
                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = OPCODE_TOFLOAT;
                    self.compiler.src_buffer_used += 1;
                }
            }
        }
    }

    /// This function determines where to place the ToInt and ToFloat opcodes for a line.
    /// Token_count is the number of RPN symbols found previously, which doesn't include
    /// tokens like '(' and ','.
    pub fn src_figure_variable_types(&mut self, token_count: i32) {
        let mut j: i32;
        let mut destroyed: i32;

        for i in 0..token_count {
            // Look for tokens in order of their priority...
            let token = self.compiler.token_priority_list[i as usize] as i32;
            self.compiler.token_is_destroyed[token as usize] = false;

            // Look through previous tokens to find arguments for functions/operations
            let mut type_needed = VAR_INT;
            if self.compiler.token_number_to_destroy[token as usize] > 0 {
                // Look for errors with equals, increment, and decrement
                if self.compiler.token_variable_type[token as usize] == VAR_INVALID
                    && (self.compiler.token_opcode[token as usize] == OPCODE_EQUALS
                        || self.compiler.token_opcode[token as usize] == OPCODE_INCREMENT
                        || self.compiler.token_opcode[token as usize] == OPCODE_DECREMENT)
                {
                    // Need to know what type of variable is being set...  Check it...
                    if i < token_count {
                        // Make sure the token to the left is a valid data storage token...
                        let mut other_token = self.compiler.token_priority_list[i as usize + 1] as i32;
                        if self.compiler.token_opcode[other_token as usize] >= 128
                            && self.compiler.token_opcode[other_token as usize] < 224
                        {
                            if self.compiler.token_opcode[token as usize] == OPCODE_EQUALS {
                                // Check to the right for equals, now that we've checked for errors...
                                if i > 0 {
                                    other_token = self.compiler.token_priority_list[i as usize - 1] as i32;
                                    type_needed = self.compiler.token_variable_type[other_token as usize];
                                } else {
                                    log!(
                                        "ERROR:  Line {}, Missing value to right of =",
                                        self.datafile.sdf_read_line_number
                                    );
                                    self.compiler.found_error = true;
                                }
                            } else {
                                type_needed = self.compiler.token_variable_type[other_token as usize];
                            }
                        } else {
                            log!(
                                "ERROR:  Line {}, Invalid storage variable to left of =, ++, or, --",
                                self.datafile.sdf_read_line_number
                            );
                            self.compiler.found_error = true;
                        }
                    }
                }
                // Look for any floating point arguments...  This is needed for basic functions
                // and operations that can handle either float or integer...  If an Add has a float
                // and an int, the int should be changed to float and a FloatAdd performed...
                if self.compiler.token_arg_list[token as usize] == NULL {
                    destroyed = 0;
                    j = i;
                    while j > 0 && destroyed < self.compiler.token_number_to_destroy[token as usize] as i32 {
                        // Go to the last token and see if we can use it...
                        j -= 1;
                        let other_token = self.compiler.token_priority_list[j as usize] as i32;
                        if !self.compiler.token_is_destroyed[other_token as usize] {
                            // Okay, we can use it...  Check if it's a float...
                            if self.compiler.token_variable_type[other_token as usize] == VAR_FLOAT {
                                type_needed = VAR_FLOAT;
                            }
                            destroyed += 1;
                        }
                    }

                    // Now change the opcodes from IntAdd to FloatAdd...  Others too...
                    if type_needed == VAR_FLOAT && self.compiler.token_opcode[token as usize] <= OPCODE_NEGATE {
                        self.compiler.token_opcode[token as usize] += 32; // Float operations start with opcode 32...
                    }
                }
                // Fill in the correct variable type...
                if self.compiler.token_variable_type[token as usize] == VAR_INVALID {
                    self.compiler.token_variable_type[token as usize] = type_needed;
                    // Some floating point functions return integers...
                    if self.compiler.token_opcode[token as usize] >= OPCODE_F_ISEQUAL
                        && self.compiler.token_opcode[token as usize] <= OPCODE_F_LOGICALNOT
                    {
                        self.compiler.token_variable_type[token as usize] = VAR_INT;
                    }
                }

                // Now type cast any of those arguments we found...  Do the search again...
                destroyed = 0;
                j = i;
                while j > 0 && destroyed < self.compiler.token_number_to_destroy[token as usize] as i32 {
                    // Go to the last token and see if we can use it...
                    j -= 1;
                    let other_token = self.compiler.token_priority_list[j as usize] as i32;
                    if !self.compiler.token_is_destroyed[other_token as usize] {
                        // Remember that we ate it up, so other functions don't try to use it too...
                        self.compiler.token_is_destroyed[other_token as usize] = true;
                        destroyed += 1;

                        // Okay, we can use it...  Do we need to change all ints to float?
                        if self.compiler.token_arg_list[token as usize] != NULL {
                            // Looks like a function with a set argument list, so just cast any
                            // argument we need to
                            type_needed = self.mem[self.compiler.token_arg_list[token as usize]
                                + self.compiler.token_number_to_destroy[token as usize] as u32
                                - destroyed as u32];
                        }
                        if self.compiler.token_variable_type[other_token as usize] != type_needed {
                            // Don't insert ToInt or ToFloat for equates...
                            if self.compiler.token_opcode[token as usize] != OPCODE_EQUALS
                                && self.compiler.token_opcode[token as usize] != OPCODE_F_EQUALS
                            {
                                self.compiler.token_change_type[other_token as usize] = type_needed;
                            }
                        }
                    }
                }
            }
            self.compiler.last_return_type = self.compiler.token_variable_type[token as usize];
        }

        // Make sure we had the correct number of arguments
        let mut total_destroyed: i32 = 0;
        for i in 0..token_count {
            let token = self.compiler.token_priority_list[i as usize] as i32;
            if self.compiler.token_opcode[token as usize] == OPCODE_EQUALS
                || self.compiler.token_opcode[token as usize] == OPCODE_F_EQUALS
            {
                self.compiler.token_number_to_destroy[token as usize] += 1;
            }
            if self.compiler.token_number_to_destroy[token as usize] >= 0 {
                self.compiler.token_number_to_destroy[token as usize] -= 1;
            }
            total_destroyed += self.compiler.token_number_to_destroy[token as usize] as i32;
        }
        if total_destroyed != -1 {
            log!(
                "ERROR:  Line {}, Wrong number of arguments ({} to {})",
                self.datafile.sdf_read_line_number,
                total_destroyed,
                -1
            );
            self.compiler.found_error = true;
        }
    }

    /// This function searches a .RUN file's header for a given function, and returns
    /// the function's entry (offset in the header) if it finds a match.  If there weren't
    /// any matches, it returns 0.  Functionname should be all uppercase...
    pub fn src_find_function_entry(&self, mut filedata: Ptr, functionname: Ptr) -> i32 {
        // For each function in the header...
        let filedatastart = filedata;
        filedata += 32; // Skip the fast function lookups...
        let number_of_functions = self.sdf_read_unsigned_short(filedata) as i32;
        filedata += 4;
        for _i in 0..number_of_functions {
            // Check for a match...
            if self.mem.strcmp(functionname, filedata + 2) == 0 {
                return (filedata - filedatastart) as i32;
            }
            // Go to the next entry
            filedata += 2; // Skip the address
            filedata += self.mem.strlen(filedata) as u32 + 1; // Skip the name and 0
            filedata += self.mem.strlen(filedata) as u32 + 1; // Skip the return and any arguments and 0
        }
        // Didn't find a match
        0
    }

    /// This function searches a .RUN file's header for a given string, and returns
    /// the string's entry (offset in the header) if it finds a match.  If there weren't
    /// any matches, it returns 0.
    pub fn src_find_string_entry(&mut self, mut filedata: Ptr, stringname: Ptr) -> i32 {
        // For each function in the header...
        let filedatastart = filedata;
        filedata += 32; // Skip the fast function lookups...
        let number_of_functions = self.sdf_read_unsigned_short(filedata) as i32;
        filedata += 2;
        let number_of_strings = self.sdf_read_unsigned_short(filedata) as i32;
        filedata += 2;
        for _i in 0..number_of_functions {
            // Go to the next entry
            filedata += 2; // Skip the address
            filedata += self.mem.strlen(filedata) as u32 + 1; // Skip the name and 0
            filedata += self.mem.strlen(filedata) as u32 + 1; // Skip the return and any arguments and 0
        }
        for _i in 0..number_of_strings {
            // Only return strings that haven't been returned yet...  FFFF offset...
            let j = self.sdf_read_unsigned_short(filedata);
            if j == 65535 {
                // Check for a match...
                if self.mem.strcmp(stringname, filedata + 2) == 0 {
                    self.sdf_write_unsigned_short(filedata, 0);
                    return (filedata - filedatastart) as i32;
                }
            }
            // Go to the next entry
            filedata += 2; // Skip the address
            filedata += self.mem.strlen(filedata) as u32 + 1; // Skip the name and 0
        }
        // Didn't find a match
        0
    }

    /// This function may only be called after a complete headerize has been performed.  It
    /// determines the header entry location of a function based on a "file.function" type
    /// string or just a "function" string, and then returns a bit of requested information
    /// about that function.  Filename is the name of the file in which the string was found,
    /// not necessarily the file the function is found in.  It returns NULL if no matching
    /// function could be found.
    pub fn src_mega_find_function(&mut self, functionstring: Ptr, mut filename: Ptr, request: u8) -> Ptr {
        // Split a two part string into two parts by figuring out where the dot is...
        let mut must_fix_dot = false;
        let mut functionname = self.mem.strpbrk(functionstring, ".");
        if functionname != NULL {
            // Found a dot, so we should have an explicit filename...
            filename = functionstring;
            self.mem[functionname] = 0; // Split into two strings...
            must_fix_dot = true; // ...But remember to put the dot back later...
            functionname += 1;
        } else {
            // No dot, so it's just a function name, no file name
            functionname = functionstring;
        }

        // Open the file that we think it's in...
        let mut entry: Ptr = NULL;
        let mut index = self.sdf_find_filetype(filename, SDF_FILE_IS_RUN);
        let mut data: Ptr = NULL;
        if index != NULL {
            // Found the file, so now look for the function
            data = self.sdf_index_get_data(index);
            let entry_offset = self.src_find_function_entry(data, functionname) as u32;
            if entry_offset != 0 {
                entry = data + entry_offset;
            }
        }
        if entry == NULL {
            // Didn't find the function on our first guess, so let's check GENERIC.RUN
            if !must_fix_dot {
                index = self.sdf_find_filetype("GENERIC", SDF_FILE_IS_RUN);
                if index != NULL {
                    // Found the file, so now look for the function
                    data = self.sdf_index_get_data(index);
                    let entry_offset = self.src_find_function_entry(data, functionname) as u32;
                    if entry_offset != 0 {
                        entry = data + entry_offset;
                    }
                }
            }
        }

        // Put the dot back if we took it out...
        if must_fix_dot {
            self.mem[functionname - 1] = b'.';
        }

        // Now see about filling the request...
        if entry != NULL {
            // And return whatever was requested...
            if request == SRC_REQUEST_ENTRY {
                return entry;
            }
            if request == SRC_REQUEST_OFFSET {
                return data + self.sdf_read_unsigned_short(entry) as u32;
            }
            if request == SRC_REQUEST_ARGUMENTS {
                entry += 2; // Skip the offset
                entry += self.mem.strlen(entry) as u32 + 1; // Skip the function name
                return entry; // Return a pointer to the arguments
            }
            if request == SRC_REQUEST_FILESTART {
                return data;
            }
        }
        NULL
    }

    /// This function helps the RPN code figure out what a given token is.  It breaks tokens
    /// into operands, functions, and operators (filling in the corresponding flag arrays).
    pub fn src_make_arrays(&mut self, token_count: i32, filename: Ptr) {
        // Clear out the order of operation for Reverse Polish Notation
        self.compiler.line_is_a_conditional = false;
        for i in 0..token_count {
            self.compiler.token_priority[i as usize] = 0;
            self.compiler.token_variable_type[i as usize] = VAR_INVALID;
            self.compiler.token_change_type[i as usize] = VAR_INVALID;
            self.compiler.token_arg_list[i as usize] = NULL;
            self.compiler.token_is_string[i as usize] = false;
        }

        // Figure out the opcode for each token, and what type of token it is...
        for i in 0..token_count {
            self.compiler.token_opcode[i as usize] = OPCODE_CALLFUNCTION;
            self.mem.set_i32(TOKEN_EXTENSION + i as u32 * 4, -1);
            self.compiler.token_number_to_destroy[i as usize] = 0;
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "=") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_EQUALS;
                self.compiler.token_number_to_destroy[i as usize] = 1;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "+") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_ADD;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "-") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_SUBTRACT;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "*") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_MULTIPLY;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "/") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_DIVIDE;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "++") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_INCREMENT;
                self.compiler.token_number_to_destroy[i as usize] = 1;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "--") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_DECREMENT;
                self.compiler.token_number_to_destroy[i as usize] = 1;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "==") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_ISEQUAL;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "!=") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_ISNOTEQUAL;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, ">=") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_ISGREATEREQUAL;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "<=") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_ISLESSEREQUAL;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, ">") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_ISGREATER;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "<") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_ISLESSER;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "&&") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_LOGICALAND;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "||") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_LOGICALOR;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "!") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_LOGICALNOT;
                self.compiler.token_number_to_destroy[i as usize] = 1;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "&") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_BITWISEAND;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "|") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_BITWISEOR;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "<<") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_BITWISELEFT;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, ">>") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_BITWISERIGHT;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }
            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "%") == 0 {
                self.compiler.token_opcode[i as usize] = OPCODE_MODULUS;
                self.compiler.token_number_to_destroy[i as usize] = 2;
            }

            // Subtract and Negate use the same symbol, '-', so see if it's a Negate...
            if self.compiler.token_opcode[i as usize] == OPCODE_SUBTRACT {
                // Check the value to the left...
                if i > 0
                    && self.compiler.token_is_operand[i as usize - 1] as i32 == 0
                    && self.mem[TOKEN_BUFFER + i as u32 * 128 - 128] != b')'
                {
                    // It's a negate...
                    self.compiler.token_opcode[i as usize] = OPCODE_NEGATE;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                }
            }

            // We should now know if it's an operator or not...
            self.compiler.token_is_operator[i as usize] =
                (self.compiler.token_opcode[i as usize] != OPCODE_CALLFUNCTION) as u8;

            // Are we still looking?
            if self.compiler.token_opcode[i as usize] == OPCODE_CALLFUNCTION {
                // Yup...  Maybe it's an integer or a float...
                if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'I' {
                    let mut j: i32 = -1;
                    if self.mem[TOKEN_BUFFER + i as u32 * 128 + 1] >= b'0'
                        && self.mem[TOKEN_BUFFER + i as u32 * 128 + 1] <= b'9'
                    {
                        j = self.mem[TOKEN_BUFFER + i as u32 * 128 + 1] as i32 - b'0' as i32;
                        if self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] >= b'0'
                            && self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] <= b'9'
                        {
                            j *= 10;
                            j += self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] as i32 - b'0' as i32;
                        }
                        if self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] == b'.' {
                            if let Some(t1) = self.mem.scan_int(TOKEN_BUFFER + i as u32 * 128 + 3) {
                                self.mem.set_i32(TOKEN_EXTENSION + i as u32 * 4, t1);
                            }
                        }
                        if self.mem[TOKEN_BUFFER + i as u32 * 128 + 3] == b'.'
                            && self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] != 0
                        {
                            if let Some(t2) = self.mem.scan_int(TOKEN_BUFFER + i as u32 * 128 + 4) {
                                self.mem.set_i32(TOKEN_EXTENSION + i as u32 * 4, t2);
                            }
                        }
                        self.compiler.token_variable_type[i as usize] = VAR_INT;
                    }
                    if j >= 0 && j < MAX_VARIABLE as i32 {
                        self.compiler.token_opcode[i as usize] = 128 + j as u8;
                    }
                    if self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) > -1 {
                        // It's a property...  Set the variable type correctly...
                        self.compiler.token_opcode[i as usize] += 32;
                        if self.object.property_type[self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) as usize] == b'F' {
                            self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                        }
                    }
                    self.compiler.token_number_to_destroy[i as usize] = -1;
                }
                if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'F' {
                    let mut j: i32 = -1;
                    if self.mem[TOKEN_BUFFER + i as u32 * 128 + 1] >= b'0'
                        && self.mem[TOKEN_BUFFER + i as u32 * 128 + 1] <= b'9'
                    {
                        j = self.mem[TOKEN_BUFFER + i as u32 * 128 + 1] as i32 - b'0' as i32;
                        if self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] >= b'0'
                            && self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] <= b'9'
                        {
                            j *= 10;
                            j += self.mem[TOKEN_BUFFER + i as u32 * 128 + 2] as i32 - b'0' as i32;
                        }
                        self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                    }
                    if j >= 0 && j < MAX_VARIABLE as i32 {
                        self.compiler.token_opcode[i as usize] = 192 + j as u8;
                    }
                    self.compiler.token_number_to_destroy[i as usize] = -1;
                }
            }

            // Are we still looking?
            if self.compiler.token_opcode[i as usize] == OPCODE_CALLFUNCTION {
                // Yup...  Maybe it's a numerical token...
                if (self.mem[TOKEN_BUFFER + i as u32 * 128] >= b'0' && self.mem[TOKEN_BUFFER + i as u32 * 128] <= b'9')
                    || self.mem[TOKEN_BUFFER + i as u32 * 128] == b'-'
                {
                    // Does it have a dot?
                    let dotread = self.mem.strpbrk(TOKEN_BUFFER + i as u32 * 128, ".");
                    if dotread != NULL {
                        // Treat it as a numerical float
                        if let Some(t3) = self.mem.scan_float(TOKEN_BUFFER + i as u32 * 128) {
                            self.mem.set_i32(TOKEN_EXTENSION + i as u32 * 4, t3.to_bits() as i32);
                        }
                        self.compiler.token_opcode[i as usize] = 230;
                        if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "1.0") == 0 {
                            self.compiler.token_opcode[i as usize] = 226;
                        }
                        if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "1.00") == 0 {
                            self.compiler.token_opcode[i as usize] = 226;
                        }
                        if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "1.000") == 0 {
                            self.compiler.token_opcode[i as usize] = 226;
                        }
                        if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "1.0000") == 0 {
                            self.compiler.token_opcode[i as usize] = 226;
                        }
                        self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                    } else {
                        // Treat it as a numerical integer
                        if let Some(t4) = self.mem.scan_int(TOKEN_BUFFER + i as u32 * 128) {
                            self.mem.set_i32(TOKEN_EXTENSION + i as u32 * 4, t4);
                        }
                        self.compiler.token_opcode[i as usize] = 228;
                        if self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) >= -128
                            && self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) <= 127
                        {
                            self.compiler.token_opcode[i as usize] = 227;
                        }
                        if self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) < -32768
                            || self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) > 32767
                        {
                            self.compiler.token_opcode[i as usize] = 229;
                        }
                        if self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) == 0 {
                            self.compiler.token_opcode[i as usize] = 224;
                        }
                        if self.mem.i32(TOKEN_EXTENSION + i as u32 * 4) == 1 {
                            self.compiler.token_opcode[i as usize] = 225;
                        }
                        self.compiler.token_variable_type[i as usize] = VAR_INT;
                    }
                    self.compiler.token_number_to_destroy[i as usize] = -1;
                }
            }

            // Are we still looking?
            if self.compiler.token_opcode[i as usize] == OPCODE_CALLFUNCTION {
                // Yup...  Maybe it's a string...  Treat as a 4 byte integer...
                if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'"' {
                    // Cut of the last " mark...
                    let length = self.mem.strlen(TOKEN_BUFFER + i as u32 * 128 + 1);
                    self.mem[TOKEN_BUFFER + i as u32 * 128 + length as u32] = 0;

                    // Figure out the offset of the string in memory...  2 to skip address in header...
                    {
                        let t5 = TOKEN_EXTENSION + i as u32 * 4;
                        let t6 = self.src_find_string_entry(SRC_BUFFER, TOKEN_BUFFER + i as u32 * 128 + 1) + 2;
                        self.mem.set_i32(t5, t6);
                    }
                    self.compiler.token_variable_type[i as usize] = VAR_INT;

                    // Need to go back through these during functionize...
                    // ...But in order to do that, we need to remember where the opcode is...
                    // ...But we don't know where it is yet, so we'll have to wait 'til later...
                    self.compiler.token_is_string[i as usize] = true;
                    self.compiler.token_opcode[i as usize] = 229;

                    // Put the " mark back on...  Just in case there's something weird I forgot about...
                    self.mem[TOKEN_BUFFER + i as u32 * 128 + length as u32] = b'"';
                    self.compiler.token_number_to_destroy[i as usize] = -1;
                }
            }

            // We should now know if it's a function or not...
            self.compiler.token_is_function[i as usize] =
                (self.compiler.token_opcode[i as usize] == OPCODE_CALLFUNCTION) as u8;

            // We should now know if it's an operand or not...
            self.compiler.token_is_operand[i as usize] =
                1 - self.compiler.token_is_function[i as usize] - self.compiler.token_is_operator[i as usize];
            if self.mem[TOKEN_BUFFER + i as u32 * 128] == b','
                || self.mem[TOKEN_BUFFER + i as u32 * 128] == b'('
                || self.mem[TOKEN_BUFFER + i as u32 * 128] == b')'
            {
                self.compiler.token_is_operator[i as usize] = 0;
                self.compiler.token_is_function[i as usize] = 0;
                self.compiler.token_is_operand[i as usize] = 0;
                self.compiler.token_variable_type[i as usize] = VAR_INVALID;
                self.compiler.token_number_to_destroy[i as usize] = 0;
            }

            // Are we still looking?
            if self.compiler.token_is_function[i as usize] != 0 {
                // Yup...  Maybe it's a basic function...
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "IF") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_IFFALSEJUMP;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                    self.compiler.line_is_a_conditional = true;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WHILE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_IFFALSEJUMP;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                    self.compiler.line_is_a_conditional = true;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "ELSE") == 0 {
                    self.compiler.line_is_a_conditional = true;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "TOINT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_TOINT;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FLOAT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "TOFLOAT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_TOFLOAT;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "LOCALMESSAGE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_LOCALMESSAGE;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "NETWORKMESSAGE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_NETWORKMESSAGE;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "LOGMESSAGE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_LOGMESSAGE;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDSELF") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDSELF;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "SYSTEMSET") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_SYSTEMSET;
                    self.compiler.token_number_to_destroy[i as usize] = 4;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "SYSTEMGET") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_SYSTEMGET;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "DEBUGMESSAGE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_DEBUGMESSAGE;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "SQRT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_SQRT;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FLOAT;
                    self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FILEOPEN") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FILEOPEN;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FILEREADBYTE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FILEREADBYTE;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FILEWRITEBYTE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FILEWRITEBYTE;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FILEINSERT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FILEINSERT;
                    self.compiler.token_number_to_destroy[i as usize] = 4;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "SPAWN") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_SPAWN;
                    self.compiler.token_number_to_destroy[i as usize] = 5;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IFFFI;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "GOPOOF") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_GOPOOF;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "DISMOUNT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_DISMOUNT;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "ROLLDICE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_ROLLDICE;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "PLAYSOUND") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_PLAYSOUND;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "PLAYMEGASOUND") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_PLAYMEGASOUND;
                    self.compiler.token_number_to_destroy[i as usize] = 5;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IIIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "DISTANCESOUND") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_DISTANCESOUND;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "PLAYMUSIC") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_PLAYMUSIC;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "UPDATEFILES") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_UPDATEFILES;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "SIN") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_SIN;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FLOAT;
                    self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                }

                // String functions...
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRING") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRING;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGGETNUMBER") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGGETNUMBER;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGCLEAR") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGCLEAR;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGCLEARALL") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGCLEARALL;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGAPPEND") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGAPPEND;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGCOMPARE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGCOMPARE;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGLENGTH") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGLENGTH;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGCHOPLEFT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGCHOPLEFT;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGCHOPRIGHT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGCHOPRIGHT;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGGETVALUE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FILEREADBYTE;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGSETVALUE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FILEWRITEBYTE;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGRANDOMNAME") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGRANDOMNAME;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGSANITIZE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGSANITIZE;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGLANGUAGE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGLANGUAGE;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGUPPERCASE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGUPPERCASE;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "STRINGAPPENDNUMBER") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_STRINGAPPENDNUMBER;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }

                // Window functions
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWBORDER") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWBORDER;
                    self.compiler.token_number_to_destroy[i as usize] = 6;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IFFIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWSTRING") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWSTRING;
                    self.compiler.token_number_to_destroy[i as usize] = 4;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IFFI;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWMINILIST") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWMINILIST;
                    self.compiler.token_number_to_destroy[i as usize] = 6;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFIIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWSLIDER") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWSLIDER;
                    self.compiler.token_number_to_destroy[i as usize] = 5;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWIMAGE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWIMAGE;
                    self.compiler.token_number_to_destroy[i as usize] = 7;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFFFIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWTRACKER") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWTRACKER;
                    self.compiler.token_number_to_destroy[i as usize] = 10;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFFFIIIIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWBOOK") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWBOOK;
                    self.compiler.token_number_to_destroy[i as usize] = 7;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFIIIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWINPUT") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWINPUT;
                    self.compiler.token_number_to_destroy[i as usize] = 5;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWEMACS") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWEMACS;
                    self.compiler.token_number_to_destroy[i as usize] = 6;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFIIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWMEGAIMAGE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWMEGAIMAGE;
                    self.compiler.token_number_to_destroy[i as usize] = 15;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFFFFFFFFFFFIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOW3DSTART") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOW3DSTART;
                    self.compiler.token_number_to_destroy[i as usize] = 5;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFFFI;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOW3DEND") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOW3DEND;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOW3DPOSITION") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOW3DPOSITION;
                    self.compiler.token_number_to_destroy[i as usize] = 4;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFFI;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOW3DMODEL") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOW3DMODEL;
                    self.compiler.token_number_to_destroy[i as usize] = 4;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "MODELASSIGN") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_MODELASSIGN;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "PARTICLEBOUNCE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_PARTICLEBOUNCE;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOWEDITKANJI") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOWEDITKANJI;
                    self.compiler.token_number_to_destroy[i as usize] = 5;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IFFFI;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "WINDOW3DROOM") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_WINDOW3DROOM;
                    self.compiler.token_number_to_destroy[i as usize] = 7;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFFIIII;
                }

                // Other functions...
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "INDEXISLOCALPLAYER") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_INDEXISLOCALPLAYER;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDBINDING") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDBINDING;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDTARGET") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDTARGET;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDOWNER") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDOWNER;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDINDEX") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDINDEX;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDBYINDEX") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDBYINDEX;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDWINDOW") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDWINDOW;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDPARTICLE") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDPARTICLE;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "ATTACHTOTARGET") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_ATTACHTOTARGET;
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "GETDIRECTION") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_GETDIRECTION;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FLOAT_FLOAT;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "DAMAGETARGET") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_DAMAGETARGET;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "EXPERIENCEFUNCTION") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_EXPERIENCEFUNCTION;
                    self.compiler.token_number_to_destroy[i as usize] = 4;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IIII;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "ACQUIRETARGET") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_ACQUIRETARGET;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_IIF;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FINDPATH") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_FINDPATH;
                    self.compiler.token_number_to_destroy[i as usize] = 0;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_NONE;
                    self.compiler.token_variable_type[i as usize] = VAR_INT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "BUTTONPRESS") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_BUTTONPRESS;
                    self.compiler.token_number_to_destroy[i as usize] = 3;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_III;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "AUTOAIM") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_AUTOAIM;
                    self.compiler.token_number_to_destroy[i as usize] = 7;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FFIIIII;
                    self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                }
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "ROOMHEIGHTXY") == 0 {
                    self.compiler.token_opcode[i as usize] = OPCODE_ROOMHEIGHTXY;
                    self.compiler.token_number_to_destroy[i as usize] = 2;
                    self.compiler.token_arg_list[i as usize] = ARG_LIST_FLOAT_FLOAT;
                    self.compiler.token_variable_type[i as usize] = VAR_FLOAT;
                }

                // Return function...
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "RETURN") == 0 {
                    self.compiler.token_number_to_destroy[i as usize] = 1;
                    if self.compiler.last_function_returns_integer {
                        self.compiler.token_opcode[i as usize] = OPCODE_RETURNINT;
                        self.compiler.token_arg_list[i as usize] = ARG_LIST_INT;
                    } else {
                        self.compiler.token_opcode[i as usize] = OPCODE_RETURNFLOAT;
                        self.compiler.token_arg_list[i as usize] = ARG_LIST_FLOAT;
                    }
                }
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!  More basic functions
                // !!!BAD!!!
                // !!!BAD!!!
            }

            // Or it might be a user function...
            if self.compiler.token_is_function[i as usize] != 0
                && self.compiler.token_opcode[i as usize] == OPCODE_CALLFUNCTION
            {
                // Ignore else...
                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "ELSE") != 0 {
                    // Search for the function, so we can figure out what arguments it requires...
                    self.compiler.token_arg_list[i as usize] =
                        self.src_mega_find_function(TOKEN_BUFFER + i as u32 * 128, filename, SRC_REQUEST_ARGUMENTS);
                    if self.compiler.token_arg_list[i as usize] != NULL {
                        self.compiler.token_variable_type[i as usize] =
                            self.mem[self.compiler.token_arg_list[i as usize]];
                        self.compiler.token_arg_list[i as usize] += 1; // Skip the return code
                        self.compiler.token_number_to_destroy[i as usize] =
                            self.mem.strlen(self.compiler.token_arg_list[i as usize]) as i8;
                    } else {
                        // Function not found...
                        log!(
                            "ERROR:  Line {}, Unrecognized symbol {} found",
                            self.datafile.sdf_read_line_number,
                            self.mem.str(TOKEN_BUFFER + i as u32 * 128)
                        );
                        self.compiler.found_error = true;
                    }
                }
            }
        }
    }

    /// This function fills in the CallFunction addresses for a single file.  If it finds
    /// an error, the file is deleted...  This is the last stage of SRC compilation, sorta
    /// like a linker stage...  Returns FALSE if it had trouble, TRUE if not.
    pub fn src_functionize(&mut self, index: Ptr, filename: Ptr) -> bool {
        let stack = self.mem.enter();
        let newfilename = self.mem.alloca(9); // [u8; 9]
        let newfiletype = self.mem.alloca(4); // u8
        if DEVTOOL {
            log!("INFO:     Functionizing {}.RUN", self.mem.str(filename));
        }
        self.compiler.found_error = false;

        // Figure out where our data is, and where it stops
        let mut data = self.sdf_index_get_data(index);
        let lastdata = data + (self.sdf_read_unsigned_int(index + 4) & 0x00FFFFFF);
        let datastart = data;

        // Skip over the header data for this RUN file...
        data += 32; // Skip the fast function lookups...
        let number_of_functions = self.sdf_read_unsigned_short(data);
        data += 2;
        let number_of_strings = self.sdf_read_unsigned_short(data);
        data += 2;
        for _i in 0..number_of_functions as i32 {
            // Check the name to see if it's one of the fast functions...
            let mut j: i32 = -1;
            if self.mem.strcmp(data + 2, "SPAWN") == 0 {
                j = FAST_FUNCTION_SPAWN as i32;
            } else if self.mem.strcmp(data + 2, "REFRESH") == 0 {
                j = FAST_FUNCTION_REFRESH as i32;
            } else if self.mem.strcmp(data + 2, "EVENT") == 0 {
                j = FAST_FUNCTION_EVENT as i32;
            } else if self.mem.strcmp(data + 2, "AISCRIPT") == 0 {
                j = FAST_FUNCTION_AISCRIPT as i32;
            } else if self.mem.strcmp(data + 2, "BUTTONEVENT") == 0 {
                j = FAST_FUNCTION_BUTTONEVENT as i32;
            } else if self.mem.strcmp(data + 2, "GETNAME") == 0 {
                j = FAST_FUNCTION_GETNAME as i32;
            } else if self.mem.strcmp(data + 2, "UNPRESSED") == 0 {
                j = FAST_FUNCTION_UNPRESSED as i32;
            } else if self.mem.strcmp(data + 2, "FRAMEEVENT") == 0 {
                j = FAST_FUNCTION_FRAMEEVENT as i32;
            } else if self.mem.strcmp(data + 2, "MODELSETUP") == 0 {
                j = FAST_FUNCTION_MODELSETUP as i32;
            } else if self.mem.strcmp(data + 2, "DEFENSERATING") == 0 {
                j = FAST_FUNCTION_DEFENSERATING as i32;
            } else if self.mem.strcmp(data + 2, "SETUP") == 0 {
                j = FAST_FUNCTION_SETUP as i32;
            } else if self.mem.strcmp(data + 2, "DIRECTUSAGE") == 0 {
                j = FAST_FUNCTION_DIRECTUSAGE;
            } else if self.mem.strcmp(data + 2, "ENCHANTUSAGE") == 0 {
                j = FAST_FUNCTION_ENCHANTUSAGE as i32;
            }
            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!  More fast functions go here...
            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!
            if j != -1 {
                // It is a fast function, so fill in the look up table with it's entry point...
                self.mem[datastart + j as u32] = self.mem[data];
                self.mem[datastart + j as u32 + 1] = self.mem[data + 1];
            }
            // Go to the next entry
            data += 2; // Skip the address
            data += self.mem.strlen(data) as u32 + 1; // Skip the name and 0
            data += self.mem.strlen(data) as u32 + 1; // Skip the return and any arguments and 0
        }
        let mut i: i32 = 0;
        while i < number_of_strings as i32 {
            // Check each string...
            let offset = self.sdf_read_unsigned_short(data);
            if self.mem[data + 2] == b'F'
                && self.mem[data + 3] == b'I'
                && self.mem[data + 4] == b'L'
                && self.mem[data + 5] == b'E'
                && self.mem[data + 6] == b':'
            {
                // It's a weird "FILE:BLAH.BLA" type of string
                {
                    let file_idx_ptr = self.sdf_find_index(data + 2 + 5);
                    if file_idx_ptr != NULL {
                        let file_num = self.sdf_find_index_by_data(self.sdf_index_get_data(file_idx_ptr));
                        self.sdf_write_unsigned_int(datastart + offset as u32, file_num as u32);
                        // Change the push opcode from 229 (4-byte int) to 233 (file data ref)
                        if offset > 0 {
                            self.mem[datastart + offset as u32 - 1] = 233;
                        }
                    } else {
                        if self.sdf_fix_filename(data + 2 + 5, newfilename, newfiletype) {
                            if self.mem[newfiletype] == SDF_FILE_IS_RUN {
                                self.sdf_write_unsigned_int(datastart + offset as u32, 0);
                                if offset > 0 {
                                    self.mem[datastart + offset as u32 - 1] = 233;
                                }
                            } else {
                                log!(
                                    "ERROR:  {} :  File {} couldn't be found",
                                    self.mem.str(filename),
                                    self.mem.str(data + 2 + 5)
                                );
                                self.compiler.found_error = true;
                            }
                        } else {
                            log!(
                                "ERROR:  {} : File {} couldn't be found",
                                self.mem.str(filename),
                                self.mem.str(data + 2 + 5)
                            );
                            self.compiler.found_error = true;
                        }
                    }
                }
            } else {
                self.sdf_write_unsigned_int(datastart + offset as u32, data + 2 - datastart);
                // Change push opcode from 229 (4-byte int) to 232 (file-relative pointer)
                if offset > 0 {
                    self.mem[datastart + offset as u32 - 1] = 232;
                }
            }

            // Go to the next entry
            data += 2; // Skip the address
            data += self.mem.strlen(data) as u32 + 1; // Skip the name and 0
            i += 1;
        }

        // Now we're at the start of the opcodes...   Go through every opcode, looking for
        // OPCODE_CALLFUNCTION, and stick in the correct address...
        while data < lastdata && !self.compiler.found_error {
            // Read the opcode
            let opcode = self.mem[data];
            data += 1;
            if opcode == OPCODE_CALLFUNCTION {
                // Make sure there's still data left to read, before reading the extension...
                if data < lastdata - 19 {
                    // Check for errors in the extension...
                    let addresslocation = data;

                    // Skip the call address, return address, argument address, and filestart address...
                    // Data should now be at the function name
                    data += 16;

                    // Get target file start for offset calculations
                    {
                        let target_file_start = self.src_mega_find_function(data, filename, SRC_REQUEST_FILESTART);

                        // Fill in the call address (offset from target file start)
                        let mut calladdress = self.src_mega_find_function(data, filename, SRC_REQUEST_OFFSET);
                        self.sdf_write_unsigned_int(
                            addresslocation,
                            if calladdress != NULL { calladdress - target_file_start } else { 0 },
                        );

                        // Error check...
                        if calladdress == NULL {
                            // Don't destroy file, because a null address should just be ignored...
                        }

                        // Fill in the argument address...   +1 to ignore return value...
                        calladdress = self.src_mega_find_function(data, filename, SRC_REQUEST_ARGUMENTS) + 1;
                        self.sdf_write_unsigned_int(
                            addresslocation + 8,
                            if target_file_start != NULL { calladdress - target_file_start } else { 0 },
                        );

                        // Fill in the filestart address (store file number instead of pointer)
                        if target_file_start != NULL {
                            self.sdf_write_unsigned_int(
                                addresslocation + 12,
                                self.sdf_find_index_by_data(target_file_start) as u32,
                            );
                        } else {
                            self.sdf_write_unsigned_int(addresslocation + 12, 65535);
                        }

                        // Skip the function name and the trailing zero
                        data += self.mem.strlen(data) as u32 + 1;

                        // Fill in the return address...
                        self.sdf_write_unsigned_int(addresslocation + 4, data - datastart);
                    }
                } else {
                    log!("ERROR:  Ran out of data while parsing {}.RUN", self.mem.str(filename));
                    self.compiler.found_error = true;
                }
            } else {
                // Skip over the extensions of the boring non-function opcodes...
                if opcode == OPCODE_JUMP || opcode == OPCODE_IFFALSEJUMP {
                    data += 2;
                }
                if opcode & 224 == 160 {
                    data += 1; // integer.property...
                }
                if opcode & 224 == 224 {
                    // Extended information...
                    if opcode == 227 {
                        data += 1; // 1 byte integer
                    }
                    if opcode == 228 {
                        data += 2; // 2 byte integer
                    }
                    if opcode == 229 {
                        data += 4; // 4 byte integer
                    }
                    if opcode == 230 {
                        data += 4; // 4 byte float
                    }
                    if opcode == 232 {
                        data += 4; // 4 byte file-relative pointer
                    }
                    if opcode == 233 {
                        data += 4; // 4 byte file data ref
                    }
                }
            }
        }

        // Delete the RUN file if there are any linking errors...
        if self.compiler.found_error {
            log!("FOUND:    Found error functionizing {}.RUN", self.mem.str(filename));
            self.mem.free(datastart);
            self.mem[index + 4] = SDF_FILE_IS_UNUSED;
            self.mem.leave(stack);
            return false;
        }
        self.mem.leave(stack);
        true
    }

    /// This function compiles an SRC file that has been stored in memory.  Index is a
    /// pointer to the start of the file's index in sdf_index, and can be gotten from
    /// sdf_find_index.  If the function works okay, it should create a new RUN file in the
    /// index and return TRUE.  It might also delete the original file to save space, but
    /// that's a compile time option.  If it fails it should return FALSE.
    pub fn src_compilerize(&mut self, index: Ptr, filename: Ptr) -> bool {
        let stack = self.mem.enter();
        let tempstring = self.mem.alloca(16); // [u8; 16]
        let mut num_int_variables: i32 = 0;
        let mut num_float_variables: i32 = 0;

        // Don't create the RUN file if we find any errors...
        self.compiler.found_error = false;

        // Undefine any variables and defines used by the last file
        self.src_undefine_level(SRC_TEMPORARY_FILE);

        // Clear out our jump data...
        for i in 0..SRC_MAX_INDENT {
            self.compiler.last_jump_type_found[i as usize] = SRC_JUMP_INVALID;
        }
        let mut last_indent: u8 = 0;
        self.compiler.last_function_returns_integer = true;

        // Remember what variables have been set (for generating errors)
        for i in 0..MAX_VARIABLE as i32 {
            self.compiler.float_variable_set[i as usize] = false;
            self.compiler.int_variable_set[i as usize] = false;
        }

        // Copy all of the data from the header (that we already compiled)...
        let oldindex = self.sdf_find_filetype(filename, SDF_FILE_IS_RUN);
        // Original, Headerized data
        let data: Ptr;
        if oldindex != NULL {
            data = self.sdf_index_get_data(oldindex);
            self.compiler.src_buffer_used = self.sdf_read_unsigned_int(oldindex + 4) as u16;
            self.mem.copy(SRC_BUFFER, data, self.compiler.src_buffer_used as u32);
        } else {
            // Can't proceed without a header...
            log!("ERROR:  Header file for {}.SRC wasn't generated, can't compile", self.mem.str(filename));
            self.mem.leave(stack);
            return false;
        }

        // Just like sdf_open...
        self.datafile.sdf_read_first_line = 0;
        self.datafile.sdf_read_remaining = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;
        self.datafile.sdf_read_file = self.sdf_index_get_data(index);
        self.datafile.sdf_read_line_number = 0;

        self.compiler.next_token_may_be_negative = true;
        let mut indent: u8 = 0;

        // Make a list of all the functions in this file...  Figure out offsets in another pass...
        while self.sdf_read_line() {
            // Count the indentation (by 2's), and skip over any whitespace...
            indent = self.count_indentation(self.datafile.sdf_read_file) as u8;
            self.datafile.sdf_read_file += indent as u32;
            self.datafile.sdf_read_remaining -= indent as i32;
            indent >>= 1;

            // Check for a #define...
            if self.mem[self.datafile.sdf_read_file] == b'#'
                && self.mem[self.datafile.sdf_read_file + 1] == b'd'
                && self.mem[self.datafile.sdf_read_file + 2] == b'e'
                && self.mem[self.datafile.sdf_read_file + 3] == b'f'
                && self.mem[self.datafile.sdf_read_file + 4] == b'i'
                && self.mem[self.datafile.sdf_read_file + 5] == b'n'
                && self.mem[self.datafile.sdf_read_file + 6] == b'e'
            {
                self.datafile.sdf_read_file += 7;
                self.datafile.sdf_read_remaining -= 7;
                if self.src_read_token(TOKEN_BUFFER) {
                    self.src_add_define(TOKEN_BUFFER, self.datafile.sdf_read_file, SRC_TEMPORARY_FILE);
                }
            }
        }

        // Just like sdf_open...
        self.datafile.sdf_read_first_line = 0;
        self.datafile.sdf_read_remaining = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;
        self.datafile.sdf_read_file = self.sdf_index_get_data(index);
        self.datafile.sdf_read_line_number = 0;

        // For each line in the file...
        let mut tempptr: Ptr;
        while self.sdf_read_line() {
            // Count the indentation (by 2's), and skip over any whitespace...
            indent = self.count_indentation(self.datafile.sdf_read_file) as u8;
            self.datafile.sdf_read_file += indent as u32;
            self.datafile.sdf_read_remaining -= indent as i32;
            indent >>= 1;

            self.compiler.next_token_may_be_negative = true;

            if self.mem[self.datafile.sdf_read_file] != b'#' {
                // Get all of the tokens in the line...
                let mut token_count: i32 = 0;
                let mut keepgoing = true;
                while keepgoing {
                    keepgoing = false;
                    if token_count < SRC_MAX_TOKEN && self.src_read_token(TOKEN_BUFFER + token_count as u32 * 128) {
                        // Undefine any variables used by the last function
                        if indent == 0 && token_count == 0 {
                            self.src_undefine_level(SRC_TEMPORARY_FUNCTION);
                            num_int_variables = 0;
                            num_float_variables = 0;
                            // Remember what variables have been set (for generating errors)
                            for i in 0..MAX_VARIABLE as i32 {
                                self.compiler.float_variable_set[i as usize] = false;
                                self.compiler.int_variable_set[i as usize] = false;
                            }
                        }

                        // See if the token is defined
                        let mut define = self.src_get_define(TOKEN_BUFFER + token_count as u32 * 128);
                        if define > -1 {
                            // Save the read line stuff...
                            let tempint = self.datafile.sdf_read_remaining;
                            tempptr = self.datafile.sdf_read_file;
                            let tempnum = self.datafile.sdf_read_line_number;
                            let tempnext = self.compiler.next_token_may_be_negative;

                            // Read in all of the tokens in the #define...
                            self.compiler.next_token_may_be_negative = true;
                            self.datafile.sdf_read_remaining = SRC_MAX_TOKEN_SIZE;
                            self.datafile.sdf_read_file = DEFINE_VALUE + define as u32 * 128;
                            let mut stillgoing = true;
                            while stillgoing {
                                stillgoing = false;
                                if token_count < SRC_MAX_TOKEN
                                    && self.src_read_token(TOKEN_BUFFER + token_count as u32 * 128)
                                {
                                    token_count += 1;
                                    stillgoing = true;
                                }
                            }
                            token_count -= 1;

                            // Restore the read line stuff...
                            self.compiler.next_token_may_be_negative = tempnext;
                            self.datafile.sdf_read_line_number = tempnum;
                            self.datafile.sdf_read_file = tempptr;
                            self.datafile.sdf_read_remaining = tempint;
                        }

                        // See if the token has a dot style property
                        tempptr = self.mem.strpbrk(TOKEN_BUFFER + token_count as u32 * 128, ".");
                        if ((self.mem[TOKEN_BUFFER + token_count as u32 * 128] >= b'A'
                            && self.mem[TOKEN_BUFFER + token_count as u32 * 128] <= b'Z')
                            || self.mem[TOKEN_BUFFER + token_count as u32 * 128] == b'_')
                            && tempptr != NULL
                        {
                            // Looks like it is...  Need to break it into two parts...
                            // First find the property extension...
                            self.mem[tempptr] = 0;
                            let tempint = self.obj_get_property(tempptr + 1);
                            define = self.src_get_define(TOKEN_BUFFER + token_count as u32 * 128);
                            if tempint > -1 && define > -1 {
                                // Okay, we found the property and variable...  Now reguritate 'em
                                // If we didn't find anything, it may be an external function...
                                self.mem.set_str(
                                    TOKEN_BUFFER + token_count as u32 * 128,
                                    &format!("{}.{}", self.mem.str(DEFINE_VALUE + define as u32 * 128), tempint),
                                );
                            } else {
                                // Must be an external function call...  Replace the period we removed...
                                self.mem[tempptr] = b'.';
                            }
                        }

                        token_count += 1;
                        keepgoing = true;
                    }
                }

                // Did we actually read anything on this line?
                if token_count > 0 {
                    // Check for errors with if and else and while with nothing after...
                    if self.compiler.line_is_a_conditional && indent <= last_indent {
                        log!(
                            "ERROR:  {}(line {}), Conditional without a nest",
                            self.mem.str(filename),
                            self.datafile.sdf_read_line_number
                        );
                        self.compiler.found_error = true;
                    }

                    // Is this line the start of a function?
                    let mut operation_line = true;
                    if indent == 0 {
                        // It is...  Let's write down the offset so we can find it again later...
                        operation_line = false;

                        if last_indent > 0 {
                            // Close out all jumps...
                            self.src_close_jumps(indent, last_indent);

                            // Slap in a return 1, just to be on the safe side...
                            self.src_add_return_opcode();
                            last_indent = 0;
                        }

                        // Skip over the return value...
                        let mut i: i32 = 0;
                        self.compiler.last_function_returns_integer = true;
                        if self.mem.strcmp(TOKEN_BUFFER, "INT") == 0 {
                            i += 1;
                        }
                        if self.mem.strcmp(TOKEN_BUFFER, "FLOAT") == 0 {
                            self.compiler.last_function_returns_integer = false;
                            i += 1;
                        }

                        // Find the function in the RUN header...
                        let function_offset = self.src_find_function_entry(SRC_BUFFER, TOKEN_BUFFER + i as u32 * 128);
                        if function_offset != 0 {
                            // Then write down the offset...
                            self.sdf_write_unsigned_short(
                                SRC_BUFFER + function_offset as u32,
                                self.compiler.src_buffer_used,
                            );
                            i += 1;

                            // Now define any arguments...  #define value i0
                            i += 1; // Skip the parentheses
                            while i < token_count {
                                if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "INT") == 0
                                    && num_int_variables < MAX_VARIABLE as i32
                                {
                                    i += 1;
                                    if i < token_count {
                                        self.mem.set_str(tempstring, &format!("I{}", num_int_variables));
                                        self.src_add_define(
                                            TOKEN_BUFFER + i as u32 * 128,
                                            tempstring,
                                            SRC_TEMPORARY_FUNCTION,
                                        );
                                        self.compiler.int_variable_set[num_int_variables as usize] = true;
                                        num_int_variables += 1;
                                    }
                                } else if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FLOAT") == 0
                                    && num_float_variables < MAX_VARIABLE as i32
                                {
                                    i += 1;
                                    if i < token_count {
                                        self.mem.set_str(tempstring, &format!("F{}", num_float_variables));
                                        self.src_add_define(
                                            TOKEN_BUFFER + i as u32 * 128,
                                            tempstring,
                                            SRC_TEMPORARY_FUNCTION,
                                        );
                                        self.compiler.float_variable_set[num_float_variables as usize] = true;
                                        num_float_variables += 1;
                                    }
                                }
                                i += 1;
                            }
                        } else {
                            log!(
                                "ERROR:  {}(line {}), Problem with function {} (corrupt header?)",
                                self.mem.str(filename),
                                self.datafile.sdf_read_line_number,
                                self.mem.str(TOKEN_BUFFER + i as u32 * 128)
                            );
                            self.compiler.found_error = true;
                        }
                    }

                    // Check for local int and float declarations...  Use temporary defines... I0-I31, F0-F31
                    if indent == 1 {
                        if self.mem.strcmp(TOKEN_BUFFER, "INT") == 0 {
                            operation_line = false;
                            let mut i: i32 = 1;
                            while i < token_count {
                                if self.mem[TOKEN_BUFFER + i as u32 * 128] != b','
                                    && num_int_variables < MAX_VARIABLE as i32
                                {
                                    self.mem.set_str(tempstring, &format!("I{}", num_int_variables));
                                    self.src_add_define(
                                        TOKEN_BUFFER + i as u32 * 128,
                                        tempstring,
                                        SRC_TEMPORARY_FUNCTION,
                                    );
                                    num_int_variables += 1;
                                }
                                i += 1;
                            }
                        } else if self.mem.strcmp(TOKEN_BUFFER, "FLOAT") == 0 {
                            operation_line = false;
                            let mut i: i32 = 1;
                            while i < token_count {
                                if self.mem[TOKEN_BUFFER + i as u32 * 128] != b','
                                    && num_float_variables < MAX_VARIABLE as i32
                                {
                                    self.mem.set_str(tempstring, &format!("F{}", num_float_variables));
                                    self.src_add_define(
                                        TOKEN_BUFFER + i as u32 * 128,
                                        tempstring,
                                        SRC_TEMPORARY_FUNCTION,
                                    );
                                    num_float_variables += 1;
                                }
                                i += 1;
                            }
                        }
                    }

                    if operation_line {
                        // Must have a conditional to change indentation levels...
                        if indent > last_indent
                            && last_indent != 0
                            && self.compiler.last_jump_type_found[last_indent as usize] == SRC_JUMP_INVALID
                        {
                            // Throw an error
                            log!(
                                "ERROR:  {}(line {}), Must have a conditional statement to indent",
                                self.mem.str(filename),
                                self.datafile.sdf_read_line_number
                            );
                            self.compiler.found_error = true;
                        }

                        // Going down an indentation level allows us to fill in jump locations...
                        self.src_close_jumps(indent, last_indent);

                        // Remember where while's start, because we need to jump back to 'em...
                        if self.mem.strcmp(TOKEN_BUFFER, "WHILE") == 0 {
                            self.compiler.while_jumps_back_to_here[indent as usize] = self.compiler.src_buffer_used;
                        }

                        //  Moved this up a couple lines because two whiles in a row would break it...
                        //  Fixed that problem, but something else mighta broken in the process...
                        // Remember indentation level for next time
                        last_indent = indent;

                        // Clear out the RPN data and fill in some of the helper arrays...
                        self.src_make_arrays(token_count, filename);

                        // Figure out the RPN order...
                        self.compiler.token_order = 1;
                        self.src_find_priority(0, token_count - 1, false, true);

                        // Figure out type casting based on RPN data...
                        self.src_figure_variable_types(self.compiler.token_order as i32 - 1);

                        // Write out the opcode data...
                        self.src_generate_opcodes(self.compiler.token_order as i32 - 1);

                        // Figure out where to write jump locations and stuff for indentation levels
                        if !self.compiler.found_error {
                            if self.mem.strcmp(TOKEN_BUFFER, "IF") == 0 {
                                // Make sure there's an if opcode where it should be...
                                if self.compiler.src_buffer_used >= 5 {
                                    if self.mem[SRC_BUFFER + (self.compiler.src_buffer_used as u32 - 3)]
                                        == OPCODE_IFFALSEJUMP
                                    {
                                        self.compiler.put_jump_offset_here[indent as usize] =
                                            self.compiler.src_buffer_used - 2;
                                        self.compiler.last_jump_type_found[indent as usize] = SRC_JUMP_IF;
                                    } else {
                                        log!(
                                            "ERROR:  {}(line {}), Praxis syllabication error",
                                            self.mem.str(filename),
                                            self.datafile.sdf_read_line_number
                                        );
                                        self.compiler.found_error = true;
                                    }
                                } else {
                                    self.compiler.found_error = true;
                                }
                            }
                            if self.mem.strcmp(TOKEN_BUFFER, "WHILE") == 0 {
                                // Make sure there's an if opcode where it should be...
                                if self.compiler.src_buffer_used >= 5 {
                                    if self.mem[SRC_BUFFER + (self.compiler.src_buffer_used as u32 - 3)]
                                        == OPCODE_IFFALSEJUMP
                                    {
                                        self.compiler.put_jump_offset_here[indent as usize] =
                                            self.compiler.src_buffer_used - 2;
                                        self.compiler.last_jump_type_found[indent as usize] = SRC_JUMP_WHILE;
                                    } else {
                                        log!(
                                            "ERROR:  {}(line {}), Praxis syllabication error",
                                            self.mem.str(filename),
                                            self.datafile.sdf_read_line_number
                                        );
                                        self.compiler.found_error = true;
                                    }
                                } else {
                                    self.compiler.found_error = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Clean up any unresolved jumps...
        self.src_close_jumps(indent, last_indent);

        // Slap in a return 1, just to be on the safe side...
        self.src_add_return_opcode();

        if !self.compiler.found_error {
            // Allocate memory for the new file...
            let newsize = self.compiler.src_buffer_used as u32;
            let newdata = self.mem.malloc(newsize);

            if newdata != NULL {
                // Write the index...  Should overwrite headerized RUN file...
                self.sdf_index_set_data(oldindex, newdata);
                self.sdf_write_unsigned_int(oldindex + 4, newsize);
                self.mem[oldindex + 4] = SDF_FILE_IS_RUN;
                for j in 0..8i32 {
                    self.mem[oldindex + 8 + j as u32] = 0;
                }
                self.mem.copy(oldindex + 8, filename, self.mem.strlen(filename) as u32);

                // Copy the data out of the buffer, and free up the old data...
                self.mem.copy(newdata, SRC_BUFFER, newsize);
                self.mem.free(data);
                self.mem.leave(stack);
                return true;
            } else {
                log!("ERROR:  Out of memory while compilerizing {}.SRC", self.mem.str(filename));
            }
        } else {
            log!("FOUND:    Found error compilerizing {}.SRC", self.mem.str(filename));
        }

        // Delete the headerized file, since we had trouble...
        self.mem.free(data);
        self.mem[oldindex + 4] = SDF_FILE_IS_UNUSED;
        self.mem.leave(stack);
        false
    }

    /// This function runs through an SRC file that has been stored in memory and finds
    /// function information to store in the header.  This must be done for every file
    /// before compilation can occur.  Index is a pointer to the start of the file's
    /// index in sdf_index, and can be gotten from sdf_find_index.  If the function
    /// works okay, it should create a new RUN file in the index and return TRUE.  If
    /// it fails it should return FALSE.
    pub fn src_headerize(&mut self, mut index: Ptr, filename: Ptr) -> bool {
        // Don't create the RUN file if we find any errors...
        self.compiler.found_error = false;

        // Undefine any variables and defines used by the last file
        self.src_undefine_level(SRC_TEMPORARY_FILE);

        // Just like sdf_open...
        self.datafile.sdf_read_first_line = 0;
        self.datafile.sdf_read_remaining = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;
        self.datafile.sdf_read_file = self.sdf_index_get_data(index);
        self.datafile.sdf_read_line_number = 0;

        self.compiler.next_token_may_be_negative = true;

        // Pad the start of the header with fast function offsets...
        self.compiler.src_buffer_used = 0;
        for _i in 0..MAX_FAST_FUNCTION {
            // 2 bytes each...
            self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = 0;
            self.compiler.src_buffer_used += 1;
            self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = 0;
            self.compiler.src_buffer_used += 1;
        }
        // Something like this in the src_buffer...
        //   00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
        // Make a list of all the functions in this file...  Figure out offsets in another pass...
        self.compiler.src_buffer_used += 4; // Skip a word for the string count...  Filled in after counting...
        let mut number_of_functions: u16 = 0;
        while self.sdf_read_line() {
            // Count the indentation (by 2's), and skip over any whitespace...
            let mut indent = self.count_indentation(self.datafile.sdf_read_file) as u8;
            self.datafile.sdf_read_file += indent as u32;
            self.datafile.sdf_read_remaining -= indent as i32;
            indent >>= 1;

            // Skip #defines, we're only interested in functions...
            if self.mem[self.datafile.sdf_read_file] != b'#' && indent == 0 {
                // Read all of the tokens on this line...
                let mut token_count: i32 = 0;
                let mut keepgoing = true;
                while keepgoing {
                    keepgoing = false;
                    if token_count < SRC_MAX_TOKEN && self.src_read_token(TOKEN_BUFFER + token_count as u32 * 128) {
                        token_count += 1;
                        keepgoing = true;
                    }
                }

                // Did we read anything?
                if token_count > 0 {
                    // Get the return type for the function...
                    let mut i: i32 = 0;
                    let mut returncode = b'I';
                    if self.mem.strcmp(TOKEN_BUFFER, "INT") == 0 {
                        returncode = b'I';
                        i += 1;
                    }
                    if self.mem.strcmp(TOKEN_BUFFER, "FLOAT") == 0 {
                        returncode = b'F';
                        i += 1;
                    }

                    // Make sure the function has parentheses after it
                    if self.mem[TOKEN_BUFFER + i as u32 * 128 + 128] == b'(' {
                        // Now stick the function address and name in our RUN file...
                        self.mem.set_str(
                            SRC_BUFFER + self.compiler.src_buffer_used as u32,
                            &format!(
                                "{}{}{}{}",
                                0 as char,
                                0 as char,
                                self.mem.str(TOKEN_BUFFER + i as u32 * 128),
                                0 as char
                            ),
                        );
                        self.compiler.src_buffer_used += self.mem.strlen(TOKEN_BUFFER + i as u32 * 128) as u16 + 3;

                        // Now store the return code type...
                        self.mem.set_str(
                            SRC_BUFFER + self.compiler.src_buffer_used as u32,
                            &format!("{}", returncode as char),
                        );
                        self.compiler.src_buffer_used += 1;

                        // Now store any arguments types...
                        i += 2;
                        while i < token_count {
                            if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "INT") == 0 {
                                self.mem.set_str(SRC_BUFFER + self.compiler.src_buffer_used as u32, "I");
                                self.compiler.src_buffer_used += 1;
                            } else if self.mem.strcmp(TOKEN_BUFFER + i as u32 * 128, "FLOAT") == 0 {
                                self.mem.set_str(SRC_BUFFER + self.compiler.src_buffer_used as u32, "F");
                                self.compiler.src_buffer_used += 1;
                            }
                            i += 1;
                        }

                        // And zero terminate the string...
                        self.mem.set_str(SRC_BUFFER + self.compiler.src_buffer_used as u32, &format!("{}", 0 as char));
                        self.compiler.src_buffer_used += 1;
                        number_of_functions += 1;
                    } else {
                        log!(
                            "ERROR:  {}(line {}), function symbol '{}' not followed by ()",
                            self.mem.str(filename),
                            self.datafile.sdf_read_line_number,
                            self.mem.str(TOKEN_BUFFER + i as u32 * 128)
                        );
                        self.compiler.found_error = true;
                    }
                }
            }
        }
        self.sdf_write_unsigned_short(SRC_BUFFER + 32, number_of_functions);
        // Something like this in the src_buffer...
        //   00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
        //   00 03 00 00
        //   0  0  D  E  A  T  H  00 I  F  F  F  I  00
        //   0  0  B  L  A  H  00 V  00
        //   0  0  A  T  T  A  C  K  00 V  I  00
        //   Address     FunctionName      ReturnAndArgumentTypes
        // Check for errors too...
        if number_of_functions == 0 {
            log!("ERROR:  {} : No functions found", self.mem.str(filename));
            self.compiler.found_error = true;
        }
        self.datafile.sdf_read_first_line = 0;
        self.datafile.sdf_read_remaining = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;
        self.datafile.sdf_read_file = self.sdf_index_get_data(index);
        self.datafile.sdf_read_line_number = 0;

        self.compiler.next_token_may_be_negative = true;

        // Make a list of all the functions in this file...  Figure out offsets in another pass...
        while self.sdf_read_line() {
            // Count the indentation (by 2's), and skip over any whitespace...
            let indent = self.count_indentation(self.datafile.sdf_read_file) as u8;
            self.datafile.sdf_read_file += indent as u32;
            self.datafile.sdf_read_remaining -= indent as i32;

            // Check for a #define...
            if self.mem[self.datafile.sdf_read_file] == b'#'
                && self.mem[self.datafile.sdf_read_file + 1] == b'D'
                && self.mem[self.datafile.sdf_read_file + 2] == b'E'
                && self.mem[self.datafile.sdf_read_file + 3] == b'F'
                && self.mem[self.datafile.sdf_read_file + 4] == b'I'
                && self.mem[self.datafile.sdf_read_file + 5] == b'N'
                && self.mem[self.datafile.sdf_read_file + 6] == b'E'
            {
                self.datafile.sdf_read_file += 7;
                self.datafile.sdf_read_remaining -= 7;
                if self.src_read_token(TOKEN_BUFFER) {
                    self.src_add_define(TOKEN_BUFFER, self.datafile.sdf_read_file, SRC_TEMPORARY_FILE);
                }
            }
        }

        // Now search for strings to append to the header...  Just like above...
        self.datafile.sdf_read_first_line = 0;
        self.datafile.sdf_read_remaining = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;
        self.datafile.sdf_read_file = self.sdf_index_get_data(index);
        self.datafile.sdf_read_line_number = 0;

        self.compiler.next_token_may_be_negative = true;
        let mut number_of_strings: u16 = 0;
        while self.sdf_read_line() {
            // Count the indentation (by 2's), and skip over any whitespace...
            let mut indent = self.count_indentation(self.datafile.sdf_read_file) as u8;
            self.datafile.sdf_read_file += indent as u32;
            self.datafile.sdf_read_remaining -= indent as i32;
            indent >>= 1;

            // Skip #defines, we're only interested in strings...
            if self.mem[self.datafile.sdf_read_file] != b'#' && indent != 0 {
                // Read all of the tokens on this line...
                let mut token_count: i32 = 0;
                let mut keepgoing = true;
                while keepgoing {
                    keepgoing = false;
                    if token_count < SRC_MAX_TOKEN && self.src_read_token(TOKEN_BUFFER + token_count as u32 * 128) {
                        token_count += 1;
                        keepgoing = true;
                    }
                }

                // Look through all of the tokens for a string token...
                for i in 0..token_count {
                    if self.mem[TOKEN_BUFFER + i as u32 * 128] == b'"' {
                        // Found a string, so put it in the header
                        self.sdf_write_unsigned_short(SRC_BUFFER + self.compiler.src_buffer_used as u32, 65535);
                        self.compiler.src_buffer_used += 2;
                        let length = self.mem.strlen(TOKEN_BUFFER + i as u32 * 128 + 1) - 1;
                        for j in 0..length {
                            self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] =
                                self.mem[TOKEN_BUFFER + i as u32 * 128 + (j as u32 + 1)];
                            self.compiler.src_buffer_used += 1;
                        }
                        self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = 0;
                        self.compiler.src_buffer_used += 1;
                        number_of_strings += 1;
                    } else {
                        // Check for #define'd strings...
                        let def = self.src_get_define(TOKEN_BUFFER + i as u32 * 128);
                        if def >= 0 {
                            // It was a sneaky #define...  Search for " characters...
                            let mut read_char = self.mem[DEFINE_VALUE + def as u32 * 128];
                            let mut j: i32 = 0;
                            while read_char != 0 {
                                if read_char == b'"' {
                                    // Start of a string, so write it into the header...
                                    self.sdf_write_unsigned_short(
                                        SRC_BUFFER + self.compiler.src_buffer_used as u32,
                                        65535,
                                    );
                                    self.compiler.src_buffer_used += 2;
                                    j += 1;
                                    read_char = self.mem[DEFINE_VALUE + def as u32 * 128 + j as u32];
                                    while read_char != 0 && read_char != b'"' {
                                        self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = read_char;
                                        self.compiler.src_buffer_used += 1;
                                        j += 1;
                                        read_char = self.mem[DEFINE_VALUE + def as u32 * 128 + j as u32];
                                    }
                                    self.mem[SRC_BUFFER + self.compiler.src_buffer_used as u32] = 0;
                                    self.compiler.src_buffer_used += 1;
                                    number_of_strings += 1;
                                    if read_char == 0 {
                                        j -= 1;
                                    }
                                }
                                j += 1;
                                read_char = self.mem[DEFINE_VALUE + def as u32 * 128 + j as u32];
                            }
                        }
                    }
                }
            }
        }
        self.sdf_write_unsigned_short(SRC_BUFFER + 32 + 2, number_of_strings);
        // Original, pre-existing RUN file
        let mut data: Ptr = NULL;
        let make_new_file: bool;
        // Something like this in the src_buffer...
        //   00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
        //   00 03 00 02
        //   0  0  D  E  A  T  H  00 I  F  F  F  I  00
        //   0  0  B  L  A  H  00 V  00
        //   0  0  A  T  T  A  C  K  00 V  I  00
        //   0  0  B  i  g     B  o  b     i  s     c  o  o  l  00
        //   FF FF T  e  s  t     s  t  r  i  n  g  00
        //   FF FF F  I  L  E  :  T  E  S  T  .  T  X  T  00
        //   String address           String
        // Now copy the header data into a (temporary) RUN file
        if !self.compiler.found_error {
            // Do we need to make a new file, or is there an existing RUN file?
            index = self.sdf_find_filetype(filename, SDF_FILE_IS_RUN);
            if index != NULL {
                data = self.sdf_index_get_data(index);
                make_new_file = false;
            } else {
                make_new_file = true;
                // Make sure we have room in the index for a new file
                if self.datafile.sdf_extra_files <= 0 {
                    log!("ERROR: {} : No room left to add file, program must be restarted", self.mem.str(filename));
                    return false;
                }
            }

            // Allocate memory for the new file...
            let newsize = self.compiler.src_buffer_used as u32;
            let newdata = self.mem.malloc(newsize);
            if newdata != NULL {
                // Create a new index if we gotta
                if make_new_file {
                    index = self.sdf_get_new_index();
                }

                // Write the index...
                self.sdf_index_set_data(index, newdata);
                self.sdf_write_unsigned_int(index + 4, newsize);
                self.mem[index + 4] = SDF_FILE_IS_RUN;
                for j in 0..8i32 {
                    self.mem[index + 8 + j as u32] = 0;
                }
                self.mem.copy(index + 8, filename, self.mem.strlen(filename) as u32);

                // Copy the header information to the new location...
                self.mem.copy(newdata, SRC_BUFFER, newsize);

                // Get rid of the old RUN data if we replaced it...
                if !make_new_file {
                    self.mem.free(data);
                }
                return true;
            } else {
                log!("ERROR: {} : Not enough memory to create header", self.mem.str(filename));
            }
        }
        log!("FOUND:    Found error headerizing {}.SRC", self.mem.str(filename));

        // Had an error, so delete any existing file...
        index = self.sdf_find_filetype(filename, SDF_FILE_IS_RUN);
        if index != NULL {
            data = self.sdf_index_get_data(index);
            self.mem.free(data);
            self.mem[index + 4] = SDF_FILE_IS_UNUSED;
        }
        false
    }

    /// This function performs one of the three compilation stages for every SRC file we've
    /// got.  If it hits any errors, it returns FALSE, otherwise it returns TRUE.
    /// mask tells us if we want to recompile all files (SDF_ALL) or only the ones
    /// that've been updated (SDF_FLAG_WAS_UPDATED).
    pub fn src_stage_compile(&mut self, stage: u8, mask: u8) -> bool {
        let stack = self.mem.enter();
        let filename = self.mem.alloca(9); // [u8; 9]

        // Go through each file in the index
        log!("INFO:   Performing stage {} of compilation...", stage);
        let mut sofarsogood = true;
        let mut filetype: u8;
        let mut i: i32 = 0;
        while i < self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            // Check the type of file to decompress, then hand off to a subroutine...
            if self.mem[index + 4] & mask != 0 {
                filetype = self.sdf_get_filename(i, filename);
                if stage == SRC_HEADERIZE && filetype == SDF_FILE_IS_SRC {
                    sofarsogood &= self.src_headerize(index, filename);
                }
                if stage == SRC_COMPILERIZE && filetype == SDF_FILE_IS_SRC {
                    sofarsogood &= self.src_compilerize(index, filename);
                }
                if stage == SRC_FUNCTIONIZE && filetype == SDF_FILE_IS_RUN {
                    sofarsogood &= self.src_functionize(index, filename);
                }
            }
            i += 1;
        }
        if !sofarsogood {
            log!("INFO:   Had trouble with at least one of the files...");
            self.compiler.compiler_error = true; // for displaying error message
        } else {
            log!("INFO:   Completed stage {} of compilation...", stage);
        }
        self.mem.leave(stack);
        sofarsogood
    }

    pub fn src_compile_archive(&mut self, stage: u8) -> bool {
        let mut retval = true;

        if stage == SRC_FUNCTIONIZE {
            // Keep linking until all of the errors go away...
            while !self.src_stage_compile(stage, SDF_ALL) {}
        } else {
            retval = self.src_stage_compile(stage, SDF_ALL);
        }

        retval
    }

    pub fn fast_run_script(&mut self, file_start: Ptr, fast_function: u32, object_data: Ptr) {
        self.script.current_object_data = object_data;
        self.script.current_object_item = 0;
        self.script.fast_run_offset = self.sdf_read_unsigned_short(file_start + fast_function) as i32;
        if self.script.fast_run_offset != 0 {
            if self.script.looking_for_fast_function {
                self.script.fast_function_found = 1;
            }
            self.script.looking_for_fast_function = false;
            self.run_script(file_start + self.script.fast_run_offset as u32, file_start, 0, NULL, 0, NULL);
            if self.script.current_object_data != object_data {
                self.mem.set_str(DEBUG_STRING, "CURRENT_OBJECT WAS CORRUPTED!!!");
            }
        }
    }
}
