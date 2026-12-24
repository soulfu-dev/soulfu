// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const EMACS_SIZE: i32 = 2048;
pub const EMACS_HORIZ_SIZE: i32 = 74;
pub const EMACS_BAD_SIZE: i32 = 13;
pub const SYS_INVALID: i32 = 0;
pub const SYS_PLAYERDEVICE: i32 = 1;
pub const SYS_NUMJOYSTICK: i32 = 2;
pub const SYS_WINDOWSCALE: i32 = 3;
pub const SYS_KEYPRESSED: i32 = 4;
pub const SYS_KEYDOWN: i32 = 5;
pub const SYS_TOPWINDOW: i32 = 6;
pub const SYS_SFXVOLUME: i32 = 7;
pub const SYS_MUSICVOLUME: i32 = 8;
pub const SYS_MESSAGE: i32 = 9;
pub const SYS_USERLANGUAGE: i32 = 10;
pub const SYS_LANGUAGEFILE: i32 = 11;
pub const SYS_QUITGAME: i32 = 12;
pub const SYS_FILENAME: i32 = 13;
pub const SYS_FILESIZE: i32 = 14;
pub const SYS_FILEFTPFLAG: i32 = 15;
pub const SYS_FILECOUNT: i32 = 16;
pub const SYS_FILEFREE: i32 = 17;
pub const SYS_DEVTOOL: i32 = 18;
pub const SYS_CURSORDRAW: i32 = 19;
pub const SYS_CURSORPOS: i32 = 20;
pub const SYS_CURSORBUTTONDOWN: i32 = 21;
pub const SYS_MODELVIEW: i32 = 22;
pub const SYS_MODELMOVE: i32 = 23;
pub const SYS_MODELPLOP: i32 = 24;
pub const SYS_MODELSELECT: i32 = 25;
pub const SYS_MODELDELETE: i32 = 26;
pub const SYS_MODELPLOPTRIANGLE: i32 = 27;
pub const SYS_MODELDELETETRIANGLE: i32 = 28;
pub const SYS_MODELREGENERATE: i32 = 29;
pub const SYS_MODELPLOPJOINT: i32 = 30;
pub const SYS_MODELPLOPBONE: i32 = 31;
pub const SYS_MODELDELETEBONE: i32 = 32;
pub const SYS_MODELDELETEJOINT: i32 = 33;
pub const SYS_MODELJOINTSIZE: i32 = 34;
pub const SYS_MODELBONEID: i32 = 35;
pub const SYS_MODELCRUNCH: i32 = 36;
pub const SYS_MODELROTATEBONES: i32 = 37;
pub const SYS_MODELUNROTATEBONES: i32 = 38;
pub const SYS_MODELHIDE: i32 = 39;
pub const SYS_MODELTRIANGLELINES: i32 = 40;
pub const SYS_MODELCOPYPASTE: i32 = 41;
pub const SYS_MODELWELDVERTICES: i32 = 42;
pub const SYS_MODELWELDTEXVERTICES: i32 = 43;
pub const SYS_MODELFLIP: i32 = 44;
pub const SYS_MODELSCALE: i32 = 45;
pub const SYS_MODELTEXSCALE: i32 = 46;
pub const SYS_MODELANCHOR: i32 = 47;
pub const SYS_MODELTEXFLAGSALPHA: i32 = 48;
pub const SYS_MODELMAXFRAME: i32 = 49;
pub const SYS_MODELADDFRAME: i32 = 50;
pub const SYS_MODELFRAMEFLAGS: i32 = 51;
pub const SYS_MODELFRAMEACTIONNAME: i32 = 52;
pub const SYS_MODELACTIONSTART: i32 = 53;
pub const SYS_MODELADDBASEMODEL: i32 = 54;
pub const SYS_MODELFRAMEBASEMODEL: i32 = 55;
pub const SYS_MODELFRAMEOFFSETX: i32 = 56;
pub const SYS_MODELFRAMEOFFSETY: i32 = 57;
pub const SYS_MODELEXTERNALFILENAME: i32 = 58;
pub const SYS_MODELSHADOWTEXTURE: i32 = 59;
pub const SYS_MODELSHADOWALPHA: i32 = 60;
pub const SYS_MODELINTERPOLATE: i32 = 61;
pub const SYS_MODELCENTER: i32 = 62;
pub const SYS_MODELNUMTRIANGLE: i32 = 63;
pub const SYS_MODELNUMCARTOONLINE: i32 = 64;
pub const SYS_MODELSARELINKABLE: i32 = 65;
pub const SYS_MODELDETEXTURE: i32 = 66;
pub const SYS_MODELPLOPATSTRING: i32 = 67;
pub const SYS_MODELMARKFRAME: i32 = 68;
pub const SYS_MODELCOPYFRAME: i32 = 69;
pub const SYS_MODELAUTOSHADOW: i32 = 70;
pub const SYS_LASTKEYPRESSED: i32 = 71;
pub const SYS_WATERLAYERSACTIVE: i32 = 72;
pub const SYS_CARTOONMODE: i32 = 73;
pub const SYS_CURSORLASTPOS: i32 = 74;
pub const SYS_CURSORINOBJECT: i32 = 75;
pub const SYS_NUMKANJI: i32 = 76;
pub const SYS_NUMKANJITRIANGLE: i32 = 77;
pub const SYS_KANJICOPY: i32 = 78;
pub const SYS_KANJIPASTE: i32 = 79;
pub const SYS_KANJIDELETE: i32 = 80;
pub const SYS_CURSORSCREENPOS: i32 = 81;
pub const SYS_DAMAGEAMOUNT: i32 = 82;
pub const SYS_COLLISIONCHAR: i32 = 83;
pub const SYS_MAINVIDEOFRAME: i32 = 84;
pub const SYS_MAINGAMEFRAME: i32 = 85;
pub const SYS_MAINFRAMESKIP: i32 = 86;
pub const SYS_FINDDATASIZE: i32 = 87;
pub const SYS_BLOCKKEYBOARD: i32 = 88;
pub const SYS_BILLBOARDACTIVE: i32 = 89;
pub const SYS_ARCTANANGLE: i32 = 90;
pub const SYS_MAINSERVERLOCATED: i32 = 91;
pub const SYS_SHARDLIST: i32 = 92;
pub const SYS_SHARDLISTPING: i32 = 93;
pub const SYS_SHARDLISTPLAYERS: i32 = 94;
pub const SYS_VERSIONERROR: i32 = 95;
pub const SYS_JOINGAME: i32 = 96;
pub const SYS_STARTGAME: i32 = 97;
pub const SYS_LEAVEGAME: i32 = 98;
pub const SYS_NETWORKON: i32 = 99;
pub const SYS_MAINGAMEACTIVE: i32 = 100;
pub const SYS_NETWORKGAMEACTIVE: i32 = 101;
pub const SYS_TRYINGTOJOINGAME: i32 = 102;
pub const SYS_JOINPROGRESS: i32 = 103;
pub const SYS_GAMESEED: i32 = 104;
pub const SYS_LOCALPASSWORDCODE: i32 = 105;
pub const SYS_NUMNETWORKPLAYER: i32 = 106;
pub const SYS_NETWORKFINISHED: i32 = 107;
pub const SYS_SERVERSTATISTICS: i32 = 108;
pub const SYS_LOCALPLAYER: i32 = 109;
pub const SYS_SCREENSHAKE: i32 = 110;
pub const SYS_INCLUDEPASSWORD: i32 = 111;
pub const SYS_FPS: i32 = 112;
pub const SYS_RANDOMSEED: i32 = 113;
pub const SYS_MIPMAPACTIVE: i32 = 114;
pub const SYS_WATERTEXTURE: i32 = 115;
pub const SYS_PLAYERCONTROLHANDLED: i32 = 116;
pub const SYS_GLOBALSPAWN: i32 = 117;
pub const SYS_GLOBALATTACKSPIN: i32 = 118;
pub const SYS_GLOBALATTACKER: i32 = 119;
pub const SYS_DEBUGACTIVE: i32 = 120;
pub const SYS_CURRENTITEM: i32 = 121;
pub const SYS_DAMAGECOLOR: i32 = 122;
pub const SYS_ITEMREGISTRYCLEAR: i32 = 123;
pub const SYS_ITEMREGISTRYSCRIPT: i32 = 124;
pub const SYS_ITEMREGISTRYICON: i32 = 125;
pub const SYS_ITEMREGISTRYOVERLAY: i32 = 126;
pub const SYS_ITEMREGISTRYPRICE: i32 = 127;
pub const SYS_ITEMREGISTRYFLAGS: i32 = 128;
pub const SYS_ITEMREGISTRYNAME: i32 = 129;
pub const SYS_ITEMREGISTRYSTR: i32 = 130;
pub const SYS_ITEMREGISTRYDEX: i32 = 131;
pub const SYS_ITEMREGISTRYINT: i32 = 132;
pub const SYS_ITEMREGISTRYMANA: i32 = 133;
pub const SYS_ITEMREGISTRYAMMO: i32 = 134;
pub const SYS_WEAPONGRIP: i32 = 135;
pub const SYS_WEAPONMODELSETUP: i32 = 136;
pub const SYS_WEAPONEVENT: i32 = 137;
pub const SYS_WEAPONFRAMEEVENT: i32 = 138;
pub const SYS_WEAPONUNPRESSED: i32 = 139;
pub const SYS_CHARFASTFUNCTION: i32 = 140;
pub const SYS_FASTANDUGLY: i32 = 141;
pub const SYS_DEFENSERATING: i32 = 142;
pub const SYS_CLEARDEFENSERATING: i32 = 143;
pub const SYS_ITEMDEFENSERATING: i32 = 144;
pub const SYS_CURSORBUTTONPRESSED: i32 = 145;
pub const SYS_CAMERAANGLE: i32 = 146;
pub const SYS_STARTFADE: i32 = 147;
pub const SYS_MEMBUFFER: i32 = 148;
pub const SYS_ROOMUNCOMPRESS: i32 = 149;
pub const SYS_ROOMPLOPATSTRING: i32 = 150;
pub const SYS_ROOMSELECT: i32 = 151;
pub const SYS_ROOMPLOPVERTEX: i32 = 152;
pub const SYS_ROOMDELETEVERTEX: i32 = 153;
pub const SYS_ROOMWELDVERTICES: i32 = 154;
pub const SYS_ROOMCLEAREXTERIORWALL: i32 = 155;
pub const SYS_ROOMPLOPEXTERIORWALL: i32 = 156;
pub const SYS_ROOMEXTERIORWALLFLAGS: i32 = 157;
pub const SYS_ROOMPLOPWAYPOINT: i32 = 158;
pub const SYS_ROOMDELETEWAYPOINT: i32 = 159;
pub const SYS_ROOMLINKWAYPOINT: i32 = 160;
pub const SYS_ROOMUNLINKWAYPOINT: i32 = 161;
pub const SYS_ROOMDELETEBRIDGE: i32 = 162;
pub const SYS_ROOMPLOPTRIANGLE: i32 = 163;
pub const SYS_ROOMPLOPFAN: i32 = 164;
pub const SYS_ROOMDELETETRIANGLE: i32 = 165;
pub const SYS_ROOMGROUP: i32 = 166;
pub const SYS_ROOMOBJECT: i32 = 167;
pub const SYS_ROOMAUTOTEXTURE: i32 = 168;
pub const SYS_ROOMAUTOTRIM: i32 = 169;
pub const SYS_ROOMTEXTUREFLAGS: i32 = 170;
pub const SYS_ROOMHARDPLOPPER: i32 = 171;
pub const SYS_ROOMCOPYPASTE: i32 = 172;
pub const SYS_MOUSETEXT: i32 = 173;
pub const SYS_MOUSELASTOBJECT: i32 = 174;
pub const SYS_MOUSELASTITEM: i32 = 175;
pub const SYS_MOUSELASTSCRIPT: i32 = 176;
pub const SYS_BUMPABORT: i32 = 177;
pub const SYS_MODELAUTOVERTEX: i32 = 178;
pub const SYS_ITEMINDEX: i32 = 179;
pub const SYS_WEAPONREFRESHXYZ: i32 = 180;
pub const SYS_WEAPONREFRESHFLASH: i32 = 181;
pub const SYS_WEAPONREFRESHBONENAME: i32 = 182;
pub const SYS_FASTFUNCTION: i32 = 183;
pub const SYS_KEEPITEM: i32 = 184;
pub const SYS_MAKEINPUTACTIVE: i32 = 185;
pub const SYS_FREEPARTICLE: i32 = 186;
pub const SYS_GNOMIFYVECTOR: i32 = 187;
pub const SYS_GNOMIFYJOINT: i32 = 188;
pub const SYS_JOINTFROMVERTEX: i32 = 189;
pub const SYS_ROOMWATERLEVEL: i32 = 190;
pub const SYS_ROOMWATERTYPE: i32 = 191;
pub const SYS_MAPSIDENORMAL: i32 = 192;
pub const SYS_MESSAGESIZE: i32 = 193;
pub const SYS_LASTINPUTCURSORPOS: i32 = 194;
pub const SYS_MESSAGERESET: i32 = 195;
pub const SYS_FASTFUNCTIONFOUND: i32 = 196;
pub const SYS_INPUTACTIVE: i32 = 197;
pub const SYS_LOCALPLAYERINPUT: i32 = 198;
pub const SYS_ROOMMONSTERTYPE: i32 = 199;
pub const SYS_SANDTEXTURE: i32 = 200;
pub const SYS_PAYINGCUSTOMER: i32 = 201;
pub const SYS_FILESETFLAG: i32 = 202;
pub const SYS_ENCHANTCURSOR: i32 = 203;
pub const SYS_CHARACTERSCRIPTFILE: i32 = 204;
pub const SYS_PARTICLESCRIPTFILE: i32 = 205;
pub const SYS_FLIPPAN: i32 = 206;
pub const SYS_MAPCLEAR: i32 = 207;
pub const SYS_MAPROOM: i32 = 208;
pub const SYS_MAPAUTOMAPPRIME: i32 = 209;
pub const SYS_MAPAUTOMAPDRAW: i32 = 210;
pub const SYS_MAPOBJECTRECORD: i32 = 211;
pub const SYS_MAPOBJECTDEFEATED: i32 = 212;
pub const SYS_MAPDOOROPEN: i32 = 213;
pub const SYS_CAMERARESET: i32 = 214;
pub const SYS_LOCALPLAYERZ: i32 = 215;
pub const SYS_RESPAWNCHARACTER: i32 = 216;
pub const SYS_RESERVECHARACTER: i32 = 217;
pub const SYS_SWAPCHARACTERS: i32 = 218;
pub const SYS_LUCK: i32 = 219;
pub const SYS_ROOMTEXTURE: i32 = 220;
pub const SYS_DAMAGECHARACTER: i32 = 221;
pub const SYS_NETWORKSCRIPT: i32 = 222;
pub const SYS_ROOMMETALBOXITEM: i32 = 223;
pub const SYS_CAMERAZOOM: i32 = 224;
pub const SYS_CAMERASPIN: i32 = 225;
pub const SYS_ROOMRESTOCK: i32 = 226;
pub const SYS_SAVE: i32 = 227;
pub const SYS_LOAD: i32 = 228;
pub const SYS_SCREENPARAMS: i32 = 229;
pub const SYS_PAUSE: i32 = 230;
pub const SYS_MODELCHECKHACK: i32 = 255;
pub const NETWORK_SCRIPT_NEWLY_SPAWNED: i32 = 0;
pub const NETWORK_SCRIPT_EXTRA_DATA: i32 = 1;
pub const NETWORK_SCRIPT_REMOTE_INDEX: i32 = 2;
pub const NETWORK_SCRIPT_NETLIST_INDEX: i32 = 3;
pub const NETWORK_SCRIPT_X: i32 = 4;
pub const NETWORK_SCRIPT_Y: i32 = 5;
pub const NETWORK_SCRIPT_Z: i32 = 6;
pub const NETWORK_SCRIPT_FACING: i32 = 7;
pub const NETWORK_SCRIPT_ACTION: i32 = 8;
pub const NETWORK_SCRIPT_TEAM: i32 = 9;
pub const NETWORK_SCRIPT_POISON: i32 = 10;
pub const NETWORK_SCRIPT_PETRIFY: i32 = 11;
pub const NETWORK_SCRIPT_ALPHA: i32 = 12;
pub const NETWORK_SCRIPT_DEFLECT: i32 = 13;
pub const NETWORK_SCRIPT_HASTE: i32 = 14;
pub const NETWORK_SCRIPT_OTHER_ENCHANT: i32 = 15;
pub const NETWORK_SCRIPT_EQLEFT: i32 = 16;
pub const NETWORK_SCRIPT_EQRIGHT: i32 = 17;
pub const NETWORK_SCRIPT_EQCOL01: i32 = 18;
pub const NETWORK_SCRIPT_EQCOL23: i32 = 19;
pub const NETWORK_SCRIPT_EQSPEC1: i32 = 20;
pub const NETWORK_SCRIPT_EQSPEC2: i32 = 21;
pub const NETWORK_SCRIPT_EQHELM: i32 = 22;
pub const NETWORK_SCRIPT_EQBODY: i32 = 23;
pub const NETWORK_SCRIPT_EQLEGS: i32 = 24;
pub const NETWORK_SCRIPT_CLASS: i32 = 25;
pub const NETWORK_SCRIPT_MOUNT_INDEX: i32 = 26;
pub const MAP_ROOM_SRF: i32 = 0;
pub const MAP_ROOM_X: i32 = 1;
pub const MAP_ROOM_Y: i32 = 2;
pub const MAP_ROOM_DOOR_X: i32 = 3;
pub const MAP_ROOM_DOOR_Y: i32 = 4;
pub const MAP_ROOM_DOOR_Z: i32 = 5;
pub const MAP_ROOM_ROTATION: i32 = 6;
pub const MAP_ROOM_SEED: i32 = 7;
pub const MAP_ROOM_TWSET: i32 = 8;
pub const MAP_ROOM_LEVEL: i32 = 9;
pub const MAP_ROOM_FLAGS: i32 = 10;
pub const MAP_ROOM_DIFFICULTY: i32 = 11;
pub const MAP_ROOM_AREA: i32 = 12;
pub const MAP_ROOM_NEXT_ROOM: i32 = 14;
pub const MAP_ROOM_FROM_ROOM: i32 = 15;
pub const MAP_ROOM_MULTI_CONNECT: i32 = 16;
pub const MAP_ROOM_NUMBER: i32 = 17;
pub const MAP_ROOM_CURRENT: i32 = 18;
pub const MAP_ROOM_DOOR_PUSHBACK: i32 = 19;
pub const MAP_ROOM_DOOR_SPIN: i32 = 20;
pub const MAP_ROOM_LAST_TOWN: i32 = 21;
pub const MAP_ROOM_REMOVE: i32 = 128;
pub const MAP_ROOM_UPDATE_FLAGS: i32 = 254;
pub const MAP_ROOM_ADD: i32 = 255;
pub const GLOBAL_SPAWN_OWNER: i32 = 0;
pub const GLOBAL_SPAWN_TARGET: i32 = 1;
pub const GLOBAL_SPAWN_TEAM: i32 = 2;
pub const GLOBAL_SPAWN_SUBTYPE: i32 = 3;
pub const GLOBAL_SPAWN_CLASS: i32 = 4;
pub const UPDATE_END: u8 = 1;
pub const UPDATE_RECOMPILE: u8 = 2;
pub const UPDATE_SDFSAVE: u8 = 3;
pub const UPDATE_SDFREORGANIZE: u8 = 4;
pub const SELECT_ALL: i32 = 0;
pub const SELECT_REMOVE: i32 = 1;
pub const SELECT_SWAP: i32 = 2;
pub const SELECT_INVERT: i32 = 3;
pub const SELECT_CONNECTED: i32 = 4;
pub const WIN_CAMERA: u8 = 0;
pub const WIN_TARGET: u8 = 1;
pub const WIN_LIGHT: u8 = 2;
pub const WIN_ORTHO: u8 = 3;
pub const WIN_FRUSTUM: u8 = 4;
pub const POOF_SELF: i32 = 0;
pub const POOF_TARGET: i32 = 1;
pub const POOF_ALL_OTHER_WINDOWS: i32 = 2;
pub const WARN_ALL_OTHER_WINDOWS: i32 = 3;
pub const POOF_STUCK_PARTICLES: i32 = 4;
pub const POOF_TARGET_STUCK_PARTICLES: i32 = 5;
pub const POOF_ALL_PARTICLES: i32 = 6;
pub const POOF_ALL_CHARACTERS: i32 = 7;
pub const ALPHA_LIGHT: i32 = 512;
pub const FILE_EXPORT: i32 = 1;
pub const FILE_IMPORT: i32 = 2;
pub const FILE_DELETE: i32 = 3;
pub const FILE_MAKENEW: i32 = 4;
pub const FILE_SIZE: i32 = 5;
pub const AUTOAIM_TARGET: i32 = 3;
pub const AUTOAIM_CRUNCH: i32 = 4;
pub const AUTOAIM_CRUNCH_BALLISTIC: u8 = 5;
pub const MODEL_BASE_FILE: i32 = 256;
pub const MODEL_RIDER_FILE: i32 = 496;
pub const MODEL_LEFT_FILE: i32 = 520;

pub struct ScriptState {
    pub enchant_cursor_character: u16,
    pub enchant_cursor_itemindex: u16,
    pub enchant_cursor_target: u16,
    pub enchant_cursor_target_item: u8,
    /// Should be filled before run_script...
    pub current_object_data: Ptr,
    /// Ditto
    pub current_object_item: u16,
    pub script_window_x: f32,
    pub script_window_y: f32,
    pub window3d_x: f32,
    pub window3d_y: f32,
    pub window3d_w: f32,
    pub window3d_h: f32,
    pub window3d_order: u8,
    pub number_string: [u8; 256],
    pub fast_run_offset: i32,
    pub emacs_buffer_size: i32,
    pub emacs_buffer_write: i32,
    pub emacs_return_count: i32,
    pub global_luck_timer: u16,
    pub script_point: [[f32; 2]; 4],
    pub script_texpoint: [[f32; 2]; 4],
    /// Set by run_script...  Only valid if return_int_is_set == TRUE
    pub return_int: i32,
    /// Set by run_script...  Only valid if return_int_is_set == FALSE
    pub return_float: f32,
    pub global_keep_item: i32,
    pub savefile: Ptr,
    pub loadfile: Ptr,
    pub savelog: Ptr,
    pub x: i32,
    pub size: i32,
    pub slot: i32,
    pub file_index: i32,
    pub str_length: i32,
    pub file_name_type: u8,
    pub autoaim_velocity_xyz: [f32; 3],
    pub autoaim_target: u16,
    pub script_temp_e: f32,
    pub script_temp_f: f32,
    pub script_temp_y: f32,
    pub script_temp_i: i32,
    pub script_temp_j: i32,
    pub script_temp_k: i32,
    /// = FALSE;
    pub enchant_cursor_active: bool,
    /// = 6.0f;
    pub script_window_scale: f32,
    /// = FALSE;
    pub looking_for_fast_function: bool,
    /// = FALSE;
    pub fast_function_found: u8,
}

impl Default for ScriptState {
    fn default() -> Self {
        Self {
            enchant_cursor_character: 0,
            enchant_cursor_itemindex: 0,
            enchant_cursor_target: 0,
            enchant_cursor_target_item: 0,
            current_object_data: NULL,
            current_object_item: 0,
            script_window_x: 0.0,
            script_window_y: 0.0,
            window3d_x: 0.0,
            window3d_y: 0.0,
            window3d_w: 0.0,
            window3d_h: 0.0,
            window3d_order: 0,
            number_string: [0; 256],
            fast_run_offset: 0,
            emacs_buffer_size: 0,
            emacs_buffer_write: 0,
            emacs_return_count: 0,
            global_luck_timer: 0,
            script_point: [[0.0; 2]; 4],
            script_texpoint: [[0.0; 2]; 4],
            return_int: 0,
            return_float: 0.0,
            global_keep_item: 0,
            savefile: NULL,
            loadfile: NULL,
            savelog: NULL,
            x: 0,
            size: 0,
            slot: 0,
            file_index: 0,
            str_length: 0,
            file_name_type: 0,
            autoaim_velocity_xyz: [0.0; 3],
            autoaim_target: 0,
            script_temp_e: 0.0,
            script_temp_f: 0.0,
            script_temp_y: 0.0,
            script_temp_i: 0,
            script_temp_j: 0,
            script_temp_k: 0,
            enchant_cursor_active: false,
            script_window_scale: 6.0,
            looking_for_fast_function: false,
            fast_function_found: 0,
        }
    }
}

impl Game {
    /// Little function wrapper for doing an enchantment...  Assumes that all of the global
    /// enchant_cursor values are set properly...
    pub fn call_enchantment_function(&mut self) {
        if self.script.enchant_cursor_character < MAX_CHARACTER
            && self.script.enchant_cursor_target < MAX_CHARACTER
            && self.object.main_character_on[self.script.enchant_cursor_character as usize] != 0
            && self.object.main_character_on[self.script.enchant_cursor_target as usize] != 0
        {
            self.item.global_item_index = self.script.enchant_cursor_itemindex;
            let backup_object_data = self.script.current_object_data;
            let backup_object_item = self.script.current_object_item as i32;
            self.fast_run_script(
                self.item.item_type_script[self.script.enchant_cursor_itemindex as usize],
                FAST_FUNCTION_ENCHANTUSAGE,
                character_ptr(self.script.enchant_cursor_character as u32),
            );
            self.script.current_object_data = backup_object_data;
            self.script.current_object_item = backup_object_item as u16;
        }
    }

    pub fn autoaim_helper(
        &mut self,
        speed_xy: f32,
        mut speed_z: f32,
        spin: u16,
        team: u8,
        mut dexterity: u8,
        cone: u16,
        height: u8,
        function: u8,
    ) {
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!! Replace all sin() and cos() calls...
        // !!!BAD!!!
        // !!!BAD!!!
        // First find the random velocity...  Do that by picking a random angle within the cone...
        let mut i = self.random_number() as u16;
        i <<= 8;
        i |= self.random_number() as u16;
        let mut random_angle: u16;
        if cone > 0 {
            random_angle = i % cone;
        } else {
            random_angle = 0;
        }
        random_angle = spin + random_angle - (cone >> 1);
        // We've now got our random angle...  Convert to cartesian and scale...
        let mut float_angle = random_angle as f32 * 0.0000958737992429;
        let mut random_velocity_xyz: [f32; 3] = [0.0; 3];
        random_velocity_xyz[X] = cos(float_angle) * speed_xy;
        random_velocity_xyz[Y] = sin(float_angle) * speed_xy;
        if function == AUTOAIM_CRUNCH_BALLISTIC {
            speed_z *= 0.01745329; // Speed Z specifies maximum angle (in degrees...)
            float_angle = 0.78539805; // 45 degrees...
            if float_angle > speed_z {
                float_angle = speed_z;
            }
            random_velocity_xyz[Z] = speed_xy * sin(float_angle);
            float_angle = cos(float_angle);
            random_velocity_xyz[X] *= float_angle;
            random_velocity_xyz[Y] *= float_angle;
        } else {
            random_velocity_xyz[Z] = 0.0;
        }
        self.script.autoaim_target = MAX_CHARACTER;
        let mut distance_xyz: [f32; 3] = [0.0; 3];
        let mut precise_velocity_xyz: [f32; 3] = [0.0; 3];
        let mut left_normal_xy: [f32; 2] = [0.0; 2];
        let mut right_normal_xy: [f32; 2] = [0.0; 2];

        // Now find the precise angle...
        if dexterity == 0 {
            // Don't do funky thing, since our dexterity is so low...
            precise_velocity_xyz[X] = 0.0;
            precise_velocity_xyz[Y] = 0.0;
            precise_velocity_xyz[Z] = 0.0;
        } else {
            // Find the best target within the cone of attack...
            let mut best_distance: f32 = 99999999.0;
            let character_xyz = self.script.current_object_data;

            // Define the cone as two planes passing through our start location...  Each
            // plane has a different x,y normal...  Target is within' cone if dot product
            // is positive for each plane...  More like a wedge than a cone...
            let left_angle = spin - (cone >> 1);
            float_angle = left_angle as f32 * 0.0000958737992429;
            left_normal_xy[X] = -sin(float_angle);
            left_normal_xy[Y] = cos(float_angle);

            let right_angle = spin + (cone >> 1);
            float_angle = right_angle as f32 * 0.0000958737992429;
            right_normal_xy[X] = sin(float_angle);
            right_normal_xy[Y] = -cos(float_angle);

            // Now go through all characters in the room, looking for a target...
            for i in 0..MAX_CHARACTER {
                if self.object.main_character_on[i as usize] != 0 {
                    let target_data = character_ptr(i as u32);
                    if self.mem[target_data + 78] != team
                        && self.mem[target_data + 65] != ACTION_RIDE
                        && (self.mem[target_data + 65] < ACTION_KNOCK_OUT_BEGIN
                            || self.mem[target_data + 65] > ACTION_KNOCK_OUT_END
                            || team != TEAM_GOOD)
                        && self.mem.u16(target_data + 60) & CHAR_NO_COLLISION == 0
                    {
                        // Looks like a valid character, but is it closer than our best one?
                        let target_xyz = target_data;
                        distance_xyz[X] = self.mem.f32(target_xyz) - self.mem.f32(character_xyz);
                        distance_xyz[Y] = self.mem.f32(target_xyz + 4) - self.mem.f32(character_xyz + 4);
                        distance_xyz[Z] = self.mem.f32(target_xyz + 8) - self.mem.f32(character_xyz + 8);
                        let mut distance = distance_xyz[X] * distance_xyz[X]
                            + distance_xyz[Y] * distance_xyz[Y]
                            + distance_xyz[Z] * distance_xyz[Z] * 0.2; // Actually distance squared, but that should be good enough for what we're doin'...
                        if self.mem[target_data + 78] == TEAM_NEUTRAL {
                            // Neutral targets are not as important as enemies...
                            distance += 4.0;
                            distance *= 4.0;
                        }
                        if (self.mem.f32(target_xyz + 8) + self.mem[target_data + 175] as f32)
                            < self.room.room_water_level
                            && self.mem.f32(character_xyz + 8) > self.room.room_water_level
                        {
                            // Targets below water are not important if character is above water...
                            distance = best_distance + 1.0;
                        }
                        if distance < best_distance {
                            // It's pretty darn close, but is it within our cone?
                            let left_dot = distance_xyz[X] * left_normal_xy[X] + distance_xyz[Y] * left_normal_xy[Y];
                            let right_dot = distance_xyz[X] * right_normal_xy[X] + distance_xyz[Y] * right_normal_xy[Y];
                            if left_dot > 0.0 && right_dot > 0.0 {
                                // It is...  In fact, it's our best so far...
                                self.script.autoaim_target = i;
                                best_distance = distance;
                            }
                        }
                    }
                }
            }

            precise_velocity_xyz[Z] = random_velocity_xyz[Z];
            if self.script.autoaim_target < MAX_CHARACTER {
                // We found a target to aim at...
                let target_data = character_ptr(self.script.autoaim_target as u32);
                let target_xyz = target_data;
                let target_vel_xyz = target_data + 24;

                distance_xyz[X] = self.mem.f32(target_xyz) - self.mem.f32(character_xyz);
                distance_xyz[Y] = self.mem.f32(target_xyz + 4) - self.mem.f32(character_xyz + 4);
                distance_xyz[Z] = self.mem.f32(target_xyz + 8) - self.mem.f32(character_xyz + 8)
                    + (self.mem[target_data + 175] as i16 as i32 - height as i16 as i32) as f32 * 0.5;
                let mut distance = sqrt(
                    distance_xyz[X] * distance_xyz[X]
                        + distance_xyz[Y] * distance_xyz[Y]
                        + distance_xyz[Z] * distance_xyz[Z],
                );

                // Figger number of frames til we hit...
                let mut frames: f32 = 1.0;
                if speed_xy > 0.0 {
                    // Determine number of frames...
                    frames = distance / speed_xy;

                    // Lead the target by that many frames...  Only lead in xy...
                    distance_xyz[X] =
                        self.mem.f32(target_xyz) - self.mem.f32(character_xyz) + self.mem.f32(target_vel_xyz) * frames;
                    distance_xyz[Y] = self.mem.f32(target_xyz + 4) - self.mem.f32(character_xyz + 4)
                        + self.mem.f32(target_vel_xyz + 4) * frames;
                    distance = sqrt(
                        distance_xyz[X] * distance_xyz[X]
                            + distance_xyz[Y] * distance_xyz[Y]
                            + distance_xyz[Z] * distance_xyz[Z],
                    );

                    // Recalculate number of frames to hit lead position
                    frames = distance / speed_xy;
                }

                // Find the xy velocity vector...
                distance = sqrt(distance_xyz[X] * distance_xyz[X] + distance_xyz[Y] * distance_xyz[Y]);
                if distance > 0.0 {
                    distance_xyz[X] /= distance;
                    distance_xyz[Y] /= distance;
                }
                precise_velocity_xyz[X] = distance_xyz[X] * speed_xy;
                precise_velocity_xyz[Y] = distance_xyz[Y] * speed_xy;

                // Now figger the z velocity...
                if distance > 0.0 && speed_xy > 0.0 {
                    if function == AUTOAIM_CRUNCH_BALLISTIC {
                        // Simple ballistics calculation...  More complicated ones seemed to not
                        // work as well...
                        float_angle = distance_xyz[Z] / distance;
                        float_angle = atan(float_angle);
                        float_angle += frames * 0.030 / speed_xy;
                        if distance_xyz[Z] < distance && float_angle > 0.78539805 {
                            // Arc at 45' for maximum range...
                            float_angle = 0.78539805;
                        }

                        // Limit our firing angle based on the supplied argument...
                        // Also calculate the final xyz velocities...
                        if float_angle > speed_z {
                            float_angle = speed_z;
                        }
                        if float_angle < -speed_z {
                            float_angle = -speed_z;
                        }
                        precise_velocity_xyz[Z] = speed_xy * sin(float_angle);
                        float_angle = cos(float_angle);
                        precise_velocity_xyz[X] *= float_angle;
                        precise_velocity_xyz[Y] *= float_angle;
                    } else {
                        // Simple z velocity calculation...
                        // Z velocity is z distance over number of game frames it'll take to hit...
                        precise_velocity_xyz[Z] = distance_xyz[Z] / frames;

                        // Limit the z velocity...
                        precise_velocity_xyz[Z] = precise_velocity_xyz[Z].max(-speed_z).min(speed_z);
                    }
                }
            } else {
                // No target, so just try to shoot as straight as possible...
                float_angle = spin as f32 * 0.0000958737992429;
                precise_velocity_xyz[X] = cos(float_angle) * speed_xy;
                precise_velocity_xyz[Y] = sin(float_angle) * speed_xy;
                if function == AUTOAIM_CRUNCH_BALLISTIC {
                    // We're arc'ing at 45' for maximum range...
                    float_angle = 0.78539805; // 45 degrees...
                    if float_angle > speed_z {
                        float_angle = speed_z;
                    }
                    precise_velocity_xyz[Z] = speed_xy * sin(float_angle);
                    float_angle = cos(float_angle);
                    precise_velocity_xyz[X] *= float_angle;
                    precise_velocity_xyz[Y] *= float_angle;
                }
            }
        }

        // Now use our dexterity to give us a weighted average between random and precise...
        // 50 dexterity is as good as it gets for aiming...
        if dexterity > 50 {
            dexterity = 50;
        }
        let percent = dexterity as f32 / 50.0;
        let inverse = 1.0 - percent;
        self.script.autoaim_velocity_xyz[X] = random_velocity_xyz[X] * inverse + precise_velocity_xyz[X] * percent;
        self.script.autoaim_velocity_xyz[Y] = random_velocity_xyz[Y] * inverse + precise_velocity_xyz[Y] * percent;
        self.script.autoaim_velocity_xyz[Z] = precise_velocity_xyz[Z];
        // Don't do randomized z vel...  Makes it too hard...
    }

    /// Emacs helper...  Copies a line of text into the buffer
    pub fn emacs_copy(&mut self, mut call_address: Ptr) {
        if self.script.emacs_buffer_write == 0 {
            self.script.emacs_buffer_size = 0;
        }
        if self.script.emacs_buffer_write == 0 {
            self.script.emacs_return_count = 0;
        }
        while self.mem[call_address] != 0 && self.script.emacs_buffer_size < EMACS_SIZE {
            self.mem[EMACS_BUFFER + self.script.emacs_buffer_size as u32] = self.mem[call_address];
            call_address += 1;
            self.script.emacs_buffer_size += 1;
        }
        if self.script.emacs_buffer_size < EMACS_SIZE {
            self.mem[EMACS_BUFFER + self.script.emacs_buffer_size as u32] = 0;
            self.script.emacs_buffer_size += 1;
            self.script.emacs_return_count += 1;
        }
        self.script.emacs_buffer_write = self.script.emacs_buffer_size;
    }

    /// Emacs helper...  Deletes a line of text
    pub fn emacs_delete(&mut self, call_address: Ptr) {
        let mut keep_going = true;
        while self.mem[call_address] != 0 && keep_going {
            keep_going = self.sdf_insert_data(call_address, NULL, -1);
        }
        if self.mem[call_address] == 0 && keep_going {
            self.sdf_insert_data(call_address, NULL, -1);
        }
    }

    /// Emacs helper...  Pastes contents of buffer into file
    pub fn emacs_paste(&mut self, call_address: Ptr) {
        if self.script.emacs_buffer_size > 0 {
            self.sdf_insert_data(call_address, EMACS_BUFFER, self.script.emacs_buffer_size);
        }
    }

    /// This function fills in script_matrix from a bone's position...  Used to
    /// attach weapons/riders to bones.  Bone is the actual bone index...  Data_start is a pointer
    /// to the bone frame block of a character (generated...  without 11 byte header...)
    /// Data is a pointer to a character's data block...
    pub fn script_matrix_good_bone(&mut self, mut bone: u8, mut data_start: Ptr, mut data: Ptr) {
        // Figure out how many bones we have, and what the joints are for our bone...
        data = self.model_slot_get_ptr(data + 256); // Data is now start of character's model data...
        let rdy_start = data;

        // Go to base model 0...  Count bones of that one...
        data += 6;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let base_model_data = self.rdy_read_ptr(data, rdy_start) + 6;
        let num_bone = self.mem.u16(base_model_data);
        if bone as u16 > num_bone {
            bone = 0;
        }
        data = self.rdy_read_ptr(data + 16, rdy_start); // Bone data...
        data = data + ((bone as u32) << 3) + bone as u32 + 1;
        let mut joint: [u16; 2] = [0; 2];
        joint[0] = self.mem.u16(data);
        data += 2;
        joint[1] = self.mem.u16(data);

        // Skip to the bone normal data for our selected bone...
        data = data_start + ((bone as u32) << 4) + ((bone as u32) << 3);

        // Front normal...
        self.mem.set_f32(SCRIPT_MATRIX + 12, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 16, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 20, self.mem.f32(data));
        data += 4;

        // Side normal...
        self.mem.set_f32(SCRIPT_MATRIX, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 4, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 8, self.mem.f32(data));

        // Up normal...  Calculated from joint positions...
        data_start += ((num_bone as u32) << 4) + ((num_bone as u32) << 3);
        data = data_start + ((joint[1] as u32) << 3) + ((joint[1] as u32) << 2);
        self.mem.set_f32(SCRIPT_MATRIX + 24, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 28, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 32, self.mem.f32(data));
        data = data_start + ((joint[0] as u32) << 3) + ((joint[0] as u32) << 2);
        self.mem.set_f32(SCRIPT_MATRIX + 36, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 40, self.mem.f32(data));
        data += 4;
        self.mem.set_f32(SCRIPT_MATRIX + 44, self.mem.f32(data));
        self.mem.set_f32(SCRIPT_MATRIX + 24, self.mem.f32(SCRIPT_MATRIX + 24) - self.mem.f32(SCRIPT_MATRIX + 36));
        self.mem.set_f32(SCRIPT_MATRIX + 28, self.mem.f32(SCRIPT_MATRIX + 28) - self.mem.f32(SCRIPT_MATRIX + 40));
        self.mem.set_f32(SCRIPT_MATRIX + 32, self.mem.f32(SCRIPT_MATRIX + 32) - self.mem.f32(SCRIPT_MATRIX + 44));
    }

    /// This is a yicky function that gets a grip matrix from a given bone...  The bone frame
    /// data is assumed to be in mainbuffer...
    pub fn script_matrix_from_bone(&mut self, bone_name: u8) {
        let mut data = self.render.global_bone_data;
        let mut bone = self.render.global_num_bone;
        let mut joint: [u16; 2] = [0; 2];
        let mut i: u16 = 0;
        while i < self.render.global_num_bone {
            if self.mem[data] == bone_name {
                bone = i;
                joint[0] = self.mem.u16(data + 1);
                joint[1] = self.mem.u16(data + 3);
                i = self.render.global_num_bone;
            }
            data += 9;
            i += 1;
        }
        if bone < self.render.global_num_bone {
            data = self.common.mainbuffer + ((bone as u32) << 4) + ((bone as u32) << 3);

            // Front normal...
            self.mem.set_f32(SCRIPT_MATRIX + 12, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 16, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 20, self.mem.f32(data));
            data += 4;

            // Side normal...
            self.mem.set_f32(SCRIPT_MATRIX, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 4, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 8, self.mem.f32(data));

            // Up normal...  Calculated from joint positions...
            let joint_data_start = self.common.mainbuffer
                + ((self.render.global_num_bone as u32) << 4)
                + ((self.render.global_num_bone as u32) << 3);
            data = joint_data_start + ((joint[1] as u32) << 3) + ((joint[1] as u32) << 2);
            self.mem.set_f32(SCRIPT_MATRIX + 24, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 28, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 32, self.mem.f32(data));
            data = joint_data_start + ((joint[0] as u32) << 3) + ((joint[0] as u32) << 2);
            self.mem.set_f32(SCRIPT_MATRIX + 36, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 40, self.mem.f32(data));
            data += 4;
            self.mem.set_f32(SCRIPT_MATRIX + 44, self.mem.f32(data));
            self.mem.set_f32(SCRIPT_MATRIX + 24, self.mem.f32(SCRIPT_MATRIX + 24) - self.mem.f32(SCRIPT_MATRIX + 36));
            self.mem.set_f32(SCRIPT_MATRIX + 28, self.mem.f32(SCRIPT_MATRIX + 28) - self.mem.f32(SCRIPT_MATRIX + 40));
            self.mem.set_f32(SCRIPT_MATRIX + 32, self.mem.f32(SCRIPT_MATRIX + 32) - self.mem.f32(SCRIPT_MATRIX + 44));
        }
    }

    /// This function runs a script, starting with whatever opcode is at address.
    pub fn run_script(
        &mut self,
        mut address: Ptr,
        file_start: Ptr,
        mut num_int_args: u8,
        int_arg_stack: Ptr,
        mut num_float_args: u8,
        float_arg_stack: Ptr,
    ) -> bool {
        let stack = self.mem.enter();
        let int_argument = self.mem.alloca(64); // [i32; 16]
        let float_argument = self.mem.alloca(64); // [f32; 16]
        let tex_block = self.mem.alloca(20); // [Ptr; 5]
        let mut fullpath: Ptr;
        let mut int_variable: [i32; 32] = [0; 32];

        // Read in data from the arguments...
        for i in 0..num_int_args as i32 {
            int_variable[i as usize] = self.mem.i32(int_arg_stack + i as u32 * 4);
        }
        let mut float_variable: [f32; 32] = [0.0; 32];
        let mut i: i32 = 0;
        while i < num_float_args as i32 {
            float_variable[i as usize] = self.mem.f32(float_arg_stack + i as u32 * 4);
            i += 1;
        }

        // Reset the stacks...
        let mut int_stack = Stack::<i32>::new();
        let mut float_stack = Stack::<f32>::new();

        // Keep going until we hit a return...
        let mut keepgoing: i8 = 1;
        let mut f: f32;
        let mut e: f32;
        let mut return_int_is_set: bool = false;
        let mut call_address: Ptr;
        let mut return_address: Ptr;
        let mut arg_address: Ptr;
        let mut file_address: Ptr;
        let mut index: Ptr = NULL;
        while keepgoing != 0 {
            // Read the opcode
            let mut opcode = self.mem[address];
            address += 1;
            // Handle what it does....
            'sw1: {
                match opcode {
                    OPCODE_EQUALS => {
                        // Put top value from int stack into the given variable (1 byte extension)
                        i = int_stack.peek();
                        opcode = self.mem[address];
                        address += 1;
                        // Put the data into one of the variables...
                        match opcode & 224 {
                            128 => {
                                // Left operand is an integer variable...
                                int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] = i;
                            }
                            160 => {
                                // It's a property...  Get our memory address from the variable...
                                arg_address = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as u32;

                                // Then get the property number from the extension...
                                opcode = self.mem[address];
                                address += 1;

                                // Offset the arg_address to the correct memory location...
                                arg_address += self.object.property_offset[opcode as usize] as u32;
                                match self.object.property_type[opcode as usize] {
                                    VAR_INT => {
                                        // Change the integer value at arg_address...
                                        self.mem.set_i32(arg_address, i);
                                    }
                                    b'P' => {
                                        // 64-bit: store file data pointer as model_slot (file_num+1)
                                        self.model_slot_set_ptr(arg_address, i as u32);
                                    }
                                    VAR_FLOAT => {
                                        // Change the float value at arg_address...
                                        self.mem.set_f32(arg_address, i as f32);
                                    }
                                    VAR_BYTE => {
                                        // Change the byte value at arg_address...
                                        self.mem[arg_address] = i as u8;
                                    }
                                    VAR_WORD => {
                                        // Change the word value at arg_address...
                                        self.mem.set_u16(arg_address, i as u16);
                                    }
                                    VAR_STRING => {
                                        // Copy up to 15 bytes from a string token/variable
                                        call_address = i as u32;

                                        // Now read the values...
                                        i = 0;
                                        while i < 15 && self.mem[call_address] != 0 {
                                            self.mem[arg_address] = self.mem[call_address];
                                            arg_address += 1;
                                            call_address += 1;
                                            i += 1;
                                        }
                                        self.mem[arg_address] = 0;
                                    }
                                    VAR_TEXT => {
                                        // Copy up to 63 bytes from a string token/variable
                                        call_address = i as u32;

                                        // Now read the values...
                                        i = 0;
                                        while i < 63 && self.mem[call_address] != 0 {
                                            self.mem[arg_address] = self.mem[call_address];
                                            arg_address += 1;
                                            call_address += 1;
                                            i += 1;
                                        }
                                        self.mem[arg_address] = 0;
                                    }
                                    _ => {}
                                }
                            }
                            192 => {
                                // Left operand is a float variable...
                                float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] = i as f32;
                            }
                            _ => {
                                // It shouldn't ever get here...
                                log!("ERROR:  Invalid variable {} for equals command", opcode);
                            }
                        }
                    }
                    OPCODE_ADD => {
                        // Add the top value on the stack to the next to top value
                        i = int_stack.pop();
                        int_stack.apply(|v| v + i);
                    }
                    OPCODE_SUBTRACT => {
                        // Subtract the top value on the stack from the next to top value
                        i = int_stack.pop();
                        int_stack.apply(|v| v - i);
                    }
                    OPCODE_MULTIPLY => {
                        // Multiply the top value on the stack with the next to top value
                        i = int_stack.pop();
                        int_stack.apply(|v| v * i);
                    }
                    OPCODE_DIVIDE => {
                        // Divide the next to top value on the stack by the top value
                        i = int_stack.pop();
                        if i != 0 {
                            int_stack.apply(|v| v / i);
                        }
                    }
                    OPCODE_INCREMENT => {
                        // Increment a variable...  1 byte extension follows...
                        opcode = self.mem[address];
                        address += 1;
                        // Put the data into one of the variables...
                        match opcode & 224 {
                            128 => {
                                // Integer variable...
                                i = {
                                    let t1 = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize];
                                    int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] += 1;
                                    t1
                                };
                            }
                            160 => {
                                // It's a property...  Get our memory address from the variable...
                                arg_address = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as u32;

                                // Then get the property number from the extension...
                                opcode = self.mem[address];
                                address += 1;

                                // Offset the arg_address to the correct memory location...
                                arg_address += self.object.property_offset[opcode as usize] as u32;
                                match self.object.property_type[opcode as usize] {
                                    VAR_INT => {
                                        // Change the integer value at arg_address...
                                        i = {
                                            let t2 = self.mem.i32(arg_address);
                                            self.mem.set_i32(arg_address, self.mem.i32(arg_address) + 1);
                                            t2
                                        };
                                    }
                                    VAR_FLOAT => {
                                        // Change the float value at arg_address...
                                        i = {
                                            let t3 = self.mem.f32(arg_address) as i32;
                                            self.mem.set_f32(arg_address, self.mem.f32(arg_address) + 1.0);
                                            t3
                                        };
                                    }
                                    VAR_BYTE => {
                                        // Change the byte value at arg_address...
                                        i = {
                                            let t4 = self.mem[arg_address] as i32;
                                            self.mem[arg_address] += 1;
                                            t4
                                        };
                                    }
                                    VAR_WORD => {
                                        // Change the word value at arg_address...
                                        i = {
                                            let t5 = self.mem.u16(arg_address) as i32;
                                            self.mem.set_u16(arg_address, self.mem.u16(arg_address) + 1);
                                            t5
                                        };
                                    }
                                    _ => {
                                        // No effect on strings and text...
                                        log!("ERROR:  Invalid variable for increment command");
                                        i = 0;
                                    }
                                }
                            }
                            192 => {
                                // Float variable...
                                i = {
                                    let t6 = float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as i32;
                                    float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] += 1.0;
                                    t6
                                };
                            }
                            _ => {
                                // It shouldn't ever get here...
                                log!("ERROR:  Invalid variable for increment command");
                                i = 0;
                            }
                        }
                        int_stack.push(i);
                    }
                    OPCODE_DECREMENT => {
                        // Decrement a variable...  1 byte extension follows...
                        opcode = self.mem[address];
                        address += 1;
                        // Put the data into one of the variables...
                        match opcode & 224 {
                            128 => {
                                // Integer variable...
                                i = {
                                    let t7 = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize];
                                    int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] -= 1;
                                    t7
                                };
                            }
                            160 => {
                                // It's a property...  Get our memory address from the variable...
                                arg_address = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as u32;

                                // Then get the property number from the extension...
                                opcode = self.mem[address];
                                address += 1;

                                // Offset the arg_address to the correct memory location...
                                arg_address += self.object.property_offset[opcode as usize] as u32;
                                match self.object.property_type[opcode as usize] {
                                    VAR_INT => {
                                        // Change the integer value at arg_address...
                                        i = {
                                            let t8 = self.mem.i32(arg_address);
                                            self.mem.set_i32(arg_address, self.mem.i32(arg_address) - 1);
                                            t8
                                        };
                                    }
                                    VAR_FLOAT => {
                                        // Change the float value at arg_address...
                                        i = {
                                            let t9 = self.mem.f32(arg_address) as i32;
                                            self.mem.set_f32(arg_address, self.mem.f32(arg_address) - 1.0);
                                            t9
                                        };
                                    }
                                    VAR_BYTE => {
                                        // Change the byte value at arg_address...
                                        i = {
                                            let t10 = self.mem[arg_address] as i32;
                                            self.mem[arg_address] -= 1;
                                            t10
                                        };
                                    }
                                    VAR_WORD => {
                                        // Change the word value at arg_address...
                                        i = {
                                            let t11 = self.mem.u16(arg_address) as i32;
                                            self.mem.set_u16(arg_address, self.mem.u16(arg_address) - 1);
                                            t11
                                        };
                                    }
                                    _ => {
                                        // No effect on strings and text...
                                        log!("ERROR:  Invalid variable for decrement command");
                                        i = 0;
                                    }
                                }
                            }
                            192 => {
                                // Float variable...
                                i = {
                                    let t12 = float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as i32;
                                    float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] -= 1.0;
                                    t12
                                };
                            }
                            _ => {
                                // It shouldn't ever get here...
                                log!("ERROR:  Invalid variable for decrement command");
                                i = 0;
                            }
                        }
                        int_stack.push(i);
                    }
                    OPCODE_ISEQUAL => {
                        // Leave a one on the stack if the top two values are equal
                        i = int_stack.pop();
                        int_stack.apply(|v| (v == i) as u8 as i32);
                    }
                    OPCODE_ISNOTEQUAL => {
                        // Leave a one on the stack if the top two values are not equal
                        i = int_stack.pop();
                        int_stack.apply(|v| (v != i) as u8 as i32);
                    }
                    OPCODE_ISGREATEREQUAL => {
                        // Leave a one on the stack if the next to top >= top value on the stack
                        i = int_stack.pop();
                        int_stack.apply(|v| (v >= i) as u8 as i32);
                    }
                    OPCODE_ISLESSEREQUAL => {
                        // Leave a one on the stack if the next to top <= top value on the stack
                        i = int_stack.pop();
                        int_stack.apply(|v| (v <= i) as u8 as i32);
                    }
                    OPCODE_ISGREATER => {
                        // Leave a one on the stack if the next to top > top value on the stack
                        i = int_stack.pop();
                        int_stack.apply(|v| (v > i) as u8 as i32);
                    }
                    OPCODE_ISLESSER => {
                        // Leave a one on the stack if the next to top < top value on the stack
                        i = int_stack.pop();
                        int_stack.apply(|v| (v < i) as u8 as i32);
                    }
                    OPCODE_LOGICALAND => {
                        // Leave a one on the stack if both of the values are positive
                        i = int_stack.pop();
                        int_stack.apply(|v| (v != 0 && i != 0) as u8 as i32);
                    }
                    OPCODE_LOGICALOR => {
                        // Leave a one on the stack if either of the values are positive
                        i = int_stack.pop();
                        int_stack.apply(|v| (v != 0 || i != 0) as u8 as i32);
                    }
                    OPCODE_LOGICALNOT => {
                        // Perform a logical not of the top value on the stack
                        int_stack.apply(|v| (v == 0) as u8 as i32);
                    }
                    OPCODE_NEGATE => {
                        // Negates the top value on the stack
                        int_stack.apply(|v| -v);
                    }
                    OPCODE_BITWISEAND => {
                        // AND the top value on the stack with the next to top value
                        i = int_stack.pop();
                        int_stack.apply(|v| v & i);
                    }
                    OPCODE_BITWISEOR => {
                        // OR the top value on the stack with the next to top value
                        i = int_stack.pop();
                        int_stack.apply(|v| v | i);
                    }
                    OPCODE_BITWISELEFT => {
                        // Shift left the next to top value on the stack by so many places
                        i = int_stack.pop();
                        int_stack.apply(|v| v << i);
                    }
                    OPCODE_BITWISERIGHT => {
                        // Shift left the next to top value on the stack by so many places
                        i = int_stack.pop();
                        int_stack.apply(|v| v >> i);
                    }
                    OPCODE_MODULUS => {
                        // Divide the next to top value on the stack by the top value, Keep the remainder
                        i = int_stack.pop();
                        if i != 0 {
                            int_stack.apply(|v| v % i);
                        }
                    }
                    OPCODE_LOCALMESSAGE => {
                        // Spits a string into the message buffer...
                        call_address = int_stack.pop() as u32; // Message string
                        arg_address = int_stack.pop() as u32; // Speaker name string
                        self.message_add(call_address, arg_address, false); // No sanitize...
                        int_stack.push(1);
                    }
                    OPCODE_LOGMESSAGE => {
                        // Spits a string into the log file
                        call_address = int_stack.pop() as u32; // String
                        log!("{}", self.mem.str(call_address));
                        int_stack.push(1);
                    }
                    OPCODE_FINDSELF => {
                        // Returns the address of the current object...  For property addressing...
                        int_stack.push(self.script.current_object_data as i32);
                    }
                    OPCODE_SYSTEMSET => {
                        // Write data to special system values
                        let mut m = int_stack.pop(); // New value...
                        let mut k = int_stack.pop(); // SubNumber...  like Button 5
                        let mut j = int_stack.pop(); // Number...  like Player 2
                        i = int_stack.pop(); // Type...
                        opcode = 1;
                        match i {
                            SYS_INVALID => {}
                            SYS_PLAYERDEVICE => {
                                // k is the local player number, j is the request type (DEVICE_NUMBER, DEVICE_LEFT_BUTTON, etc.)
                                // m is the new value (DEVICE_JOYSTICK_0, DEVICE_BUTTON_0, etc.)
                                // Returns FALSE if the change wasn't accepted...
                                j &= MAX_LOCAL_PLAYER - 1;
                                if k == PLAYER_DEVICE_TYPE {
                                    // Setting the main player device type...
                                    if m >= PLAYER_DEVICE_JOYSTICK_1 as i32 {
                                        // Need to check if the joystick is already used...
                                        i = 0;
                                        while i < MAX_LOCAL_PLAYER {
                                            if i != j && self.input.player_device_type[i as usize] as i32 == m {
                                                opcode = 0;
                                            }
                                            i += 1;
                                        }

                                        // Also check if joystick exists...
                                        if m - 1 > self.input.num_joystick {
                                            // Trying to use an unconnected joystick...
                                            opcode = 0;
                                        }
                                    }
                                    if opcode != 0 {
                                        // No conflicts...
                                        self.input.player_device_type[j as usize] = m as u8;
                                    }
                                } else {
                                    // Setting one of the button bindings...
                                    if (0..MAX_PLAYER_DEVICE_BUTTON).contains(&k) {
                                        // Check for key conflicts for keyboard...
                                        opcode = 1;
                                        if self.input.player_device_type[j as usize] == PLAYER_DEVICE_KEYBOARD {
                                            self.script.script_temp_j = 0;
                                            while self.script.script_temp_j < MAX_LOCAL_PLAYER {
                                                if self.script.script_temp_j != j
                                                    && self.input.player_device_type[self.script.script_temp_j as usize]
                                                        == PLAYER_DEVICE_KEYBOARD
                                                {
                                                    self.script.script_temp_k = 0;
                                                    while self.script.script_temp_k < MAX_PLAYER_DEVICE_BUTTON {
                                                        if self.input.player_device_button
                                                            [self.script.script_temp_j as usize]
                                                            [self.script.script_temp_k as usize]
                                                            as i32
                                                            == m
                                                        {
                                                            opcode = 0;
                                                            self.script.script_temp_j = MAX_LOCAL_PLAYER;
                                                            self.script.script_temp_k = MAX_PLAYER_DEVICE_BUTTON;
                                                        }
                                                        self.script.script_temp_k += 1;
                                                    }
                                                }
                                                self.script.script_temp_j += 1;
                                            }
                                        }
                                        if opcode != 0 {
                                            // No conflicts...
                                            self.input.player_device_button[j as usize][k as usize] = m as u16;
                                        }
                                    }
                                }
                            }
                            SYS_WINDOWSCALE => {
                                self.script.script_window_scale = m as f32 / 600.0 + 6.0;
                            }
                            SYS_TOPWINDOW => {
                                // Delay window ordering effect until after all windows have been drawn...
                                {
                                    self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                        ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE) as u16;
                                    self.object.promotion_count += 1;
                                }
                            }
                            SYS_SFXVOLUME => {
                                self.sound.master_sfx_volume = m as u8;
                            }
                            SYS_MUSICVOLUME => {
                                self.sound.master_music_volume = m as u8;
                            }
                            SYS_USERLANGUAGE => {
                                if m < LANGUAGE_MAX {
                                    self.engine.user_language = m as u8;
                                }
                                if self.engine.language_file[self.engine.user_language as usize] == NULL {
                                    self.engine.user_language = 0;
                                }
                                if self.engine.language_file[self.engine.user_language as usize] != NULL {
                                    self.engine.user_language_phrases = self.sdf_read_unsigned_int(
                                        self.engine.language_file[self.engine.user_language as usize],
                                    ) as i32;
                                } else {
                                    self.engine.user_language_phrases = 0;
                                }
                            }
                            SYS_LANGUAGEFILE => {
                                if j < LANGUAGE_MAX {
                                    self.engine.language_file[j as usize] = m as u32;
                                }
                            }
                            SYS_QUITGAME => {
                                self.engine.quitgame = m as u8;
                            }
                            SYS_FILEFTPFLAG => {
                                if j < self.datafile.sdf_num_files {
                                    if m != 0 {
                                        self.mem[index + 4] |= SDF_FLAG_NO_UPDATE;
                                    } else {
                                        self.mem[index + 4] &= !SDF_FLAG_NO_UPDATE;
                                    }
                                }
                            }
                            SYS_CURSORDRAW => {
                                self.input.mouse_draw = m as u8;
                            }
                            SYS_MODELVIEW => {
                                self.render.selection_view = m as u8;
                            }
                            SYS_MODELMOVE => {
                                self.render.selection_move = m as u8;
                            }
                            SYS_MODELPLOP => {
                                if self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT] {
                                    // Snapped to nearest quarter foot plop...
                                    self.mem.set_f32(
                                        SELECT_CENTER_XYZ,
                                        (self.mem.f32(SELECT_CENTER_XYZ) * 4.0) as i32 as f32 * 0.25,
                                    );
                                    self.mem.set_f32(
                                        SELECT_CENTER_XYZ + 4,
                                        (self.mem.f32(SELECT_CENTER_XYZ + 4) * 4.0) as i32 as f32 * 0.25,
                                    );
                                    self.mem.set_f32(
                                        SELECT_CENTER_XYZ + 8,
                                        (self.mem.f32(SELECT_CENTER_XYZ + 8) * 4.0) as i32 as f32 * 0.25,
                                    );
                                    self.render_insert_vertex(j as u32, k as u16, SELECT_CENTER_XYZ, 0, MAX_VERTEX);
                                } else {
                                    // Normal plop vertex...
                                    self.render_insert_vertex(j as u32, k as u16, SELECT_CENTER_XYZ, 0, MAX_VERTEX);
                                }
                            }
                            SYS_MODELSELECT => {
                                if j == SELECT_CONNECTED {
                                    self.render.selection_close_type = BORDER_SPECIAL_SELECT_CONNECTED;
                                } else if j == SELECT_INVERT {
                                    self.render.selection_close_type = BORDER_SPECIAL_SELECT_INVERT;
                                } else if j == SELECT_SWAP {
                                    if m < self.render.select_num as i32 && k < self.render.select_num as i32 {
                                        j = self.render.select_list[m as usize] as i32;
                                        e = self.mem.f32(SELECT_XYZ + m as u32 * 12);
                                        f = self.mem.f32(SELECT_XYZ + m as u32 * 12 + 4);
                                        self.script.script_temp_e = self.mem.f32(SELECT_XYZ + m as u32 * 12 + 8);
                                        call_address = self.mem.u32(SELECT_DATA + m as u32 * 4);

                                        self.render.select_list[m as usize] = self.render.select_list[k as usize];
                                        self.mem.set_f32(
                                            SELECT_XYZ + m as u32 * 12,
                                            self.mem.f32(SELECT_XYZ + k as u32 * 12),
                                        );
                                        self.mem.set_f32(
                                            SELECT_XYZ + m as u32 * 12 + 4,
                                            self.mem.f32(SELECT_XYZ + k as u32 * 12 + 4),
                                        );
                                        self.mem.set_f32(
                                            SELECT_XYZ + m as u32 * 12 + 8,
                                            self.mem.f32(SELECT_XYZ + k as u32 * 12 + 8),
                                        );
                                        self.mem.set_u32(
                                            SELECT_DATA + m as u32 * 4,
                                            self.mem.u32(SELECT_DATA + k as u32 * 4),
                                        );

                                        self.render.select_list[k as usize] = j as u16;
                                        self.mem.set_f32(SELECT_XYZ + k as u32 * 12, e);
                                        self.mem.set_f32(SELECT_XYZ + k as u32 * 12, f);
                                        self.mem.set_f32(SELECT_XYZ + k as u32 * 12, self.script.script_temp_e);
                                        self.mem.set_u32(SELECT_DATA + k as u32 * 4, call_address);
                                    }
                                } else if j == SELECT_REMOVE {
                                    self.select_remove(m as u16);
                                } else if j == SELECT_ALL {
                                    if m != 0 {
                                        self.render.selection_close_type = BORDER_SPECIAL_SELECT_ALL;
                                    } else {
                                        {
                                            self.render.select_num = 0;
                                        }
                                    }
                                }
                            }
                            SYS_MODELDELETE => {
                                if self.render.select_num > 0 {
                                    i = 50000;
                                    while i > 0 {
                                        i -= 1;
                                        if self.select_inlist(i as u16) {
                                            self.render_insert_vertex(j as u32, k as u16, NULL, i as u16, MAX_VERTEX);
                                        }
                                    }
                                    self.render.select_num = 0;
                                }
                            }
                            SYS_MODELPLOPTRIANGLE => {
                                self.render_insert_triangle(j as u32, k as u16, 1, m as u8);
                            }
                            SYS_MODELDELETETRIANGLE => {
                                self.render_insert_triangle(j as u32, k as u16, 0, m as u8);
                            }
                            SYS_MODELREGENERATE => {
                                self.render_generate_bone_normals(j as u32, k as u16);
                            }
                            SYS_MODELPLOPJOINT => {
                                self.render_insert_joint(j as u32, k as u16, SELECT_CENTER_XYZ, 0, m as u8);
                                if self.input.key_down[SCANCODE_X] {
                                    self.mem.set_f32(SELECT_CENTER_XYZ, -self.mem.f32(SELECT_CENTER_XYZ));
                                    self.render_insert_joint(j as u32, k as u16, SELECT_CENTER_XYZ, 0, m as u8);
                                    self.mem.set_f32(SELECT_CENTER_XYZ, -self.mem.f32(SELECT_CENTER_XYZ));
                                }
                            }
                            SYS_MODELPLOPBONE => {
                                self.render_insert_bone(
                                    j as u32,
                                    k as u16,
                                    self.render.select_list[0],
                                    self.render.select_list[1],
                                    true,
                                    m as u8,
                                );
                            }
                            SYS_MODELDELETEBONE => {
                                self.render_insert_bone(
                                    j as u32,
                                    k as u16,
                                    self.render.select_list[0],
                                    self.render.select_list[1],
                                    false,
                                    0,
                                );
                            }
                            SYS_MODELDELETEJOINT => {
                                self.render_insert_joint(j as u32, k as u16, NULL, self.render.select_list[0], 0);
                            }
                            SYS_MODELJOINTSIZE => {
                                i = 0;
                                while i < self.render.select_num as i32 {
                                    self.render_joint_size(
                                        j as u32,
                                        k as u16,
                                        self.render.select_list[i as usize],
                                        m as u8,
                                    );
                                    i += 1;
                                }
                            }
                            SYS_MODELBONEID => {
                                self.render_bone_id(
                                    j as u32,
                                    k as u16,
                                    self.render.select_list[0],
                                    self.render.select_list[1],
                                    m as u8,
                                );
                            }
                            SYS_MODELCRUNCH => {
                                self.render_crunch_rdy(j as u32);
                            }
                            SYS_MODELROTATEBONES => {
                                self.render_rotate_bones(j as u32, k as u16, m as i8, false);
                            }
                            SYS_MODELUNROTATEBONES => {
                                self.render_rotate_bones(j as u32, k as u16, 0, true);
                            }
                            SYS_MODELHIDE => {
                                self.hide_vertices(j as u32, k as u16, m as u8);
                            }
                            SYS_MODELTRIANGLELINES => {
                                self.render.triangle_lines = (self.render.triangle_lines + 1) & 1;
                            }
                            SYS_MODELCOPYPASTE => {
                                if m != 0 {
                                    self.render_paste_selected(j as u32, k as u16, m as u8 - 1);
                                } else {
                                    self.render_copy_selected(j as u32, k as u16);
                                }
                            }
                            SYS_MODELWELDVERTICES => {
                                self.weld_selected_vertices(j as u32, k as u16, m as u8);
                            }
                            SYS_MODELWELDTEXVERTICES => {
                                self.weld_selected_tex_vertices(j as u32, k as u16);
                            }
                            SYS_MODELFLIP => {
                                self.flip_selected_vertices(j as u32, k as u16, m as u8);
                            }
                            SYS_MODELSCALE => {
                                // Temporary tools...
                                if m == Z as i32 {
                                    self.break_anim_joints(j as u32, k as u16);
                                } else {
                                    if m == X as i32 {
                                        self.rotate_selected_vertices(j as u32, k as u16);
                                    } else {
                                        self.scale_all_joints_and_vertices(j as u32, 1.25);
                                    }
                                }
                            }
                            SYS_MODELTEXSCALE => {
                                self.scale_selected_tex_vertices(j as u32, k as u16, m as u8, 0.984375);
                            }
                            SYS_MODELANCHOR => {
                                self.render.do_anchor_swap = true;
                            }
                            SYS_MODELTEXFLAGSALPHA => {
                                call_address = self.get_start_of_triangles(j as u32, k as u16, (m >> 16) as u8);
                                if call_address != NULL && self.mem[call_address] != 0 {
                                    call_address += 1;
                                    self.mem[call_address] = (m >> 8) as u8; // Flags
                                    call_address += 1;
                                    self.mem[call_address] = m as u8; // Alpha
                                }
                            }
                            SYS_MODELADDFRAME => {
                                self.render_insert_frame(j as u32, k as u16, m as u8);
                                self.ddd_generate_model_action_list(j as u32);
                            }
                            SYS_MODELFRAMEFLAGS => {
                                call_address = self.get_start_of_frame(j as u32, k as u16);
                                if call_address != NULL {
                                    self.mem[call_address + 1] = m as u8;
                                }
                            }
                            SYS_MODELFRAMEACTIONNAME => {
                                call_address = self.get_start_of_frame(j as u32, k as u16);
                                if call_address != NULL {
                                    self.mem[call_address] = m as u8;
                                    self.ddd_generate_model_action_list(j as u32);
                                }
                            }
                            SYS_MODELADDBASEMODEL => {
                                self.render_insert_base_model(j as u32, k as u16, m as u8);
                            }
                            SYS_MODELFRAMEBASEMODEL => {
                                self.render_change_frame_base_model(j as u32, k as u16, m as u16);
                            }
                            SYS_MODELEXTERNALFILENAME => {
                                self.render_get_set_external_linkage(j as u32, k as u32);
                            }
                            SYS_MODELSHADOWTEXTURE => {
                                call_address = j as u32;
                                call_address += 6 + (ACTION_MAX << 1) + (k as u32 & 3);
                                self.mem[call_address] = m as u8;
                            }
                            SYS_MODELSHADOWALPHA => {
                                call_address = self.get_start_of_frame_shadows(j as u32, k as u16);
                                self.script.script_temp_j = j;
                                self.script.script_temp_k = k;
                                if call_address != NULL {
                                    self.script.script_temp_i = 0; // Number of bytes added to bone frame...
                                    for j in 0..4i32 {
                                        k = (m >> (j << 2) & 15) << 4; // k is the new alpha for the current shadow...  0 to 240
                                        if self.mem[call_address] != 0 {
                                            // Shadow is turned on...  Are we turning it off, or just modifying the opacity?
                                            self.mem[call_address] = k as u8;
                                            call_address += 1;
                                            if k != 0 {
                                                // Just modifying opacity...
                                                call_address += 32;
                                            } else {
                                                // Turning it off...
                                                self.sdf_insert_data(call_address, NULL, -32);
                                                {
                                                    self.render.select_num = 0;
                                                }
                                                self.script.script_temp_i -= 32;
                                            }
                                        } else {
                                            // Shadow is turned off...  Are we turning it on?
                                            self.mem[call_address] = k as u8;
                                            call_address += 1;
                                            if k != 0 {
                                                // Turning it on...
                                                self.sdf_insert_data(call_address, NULL, 32);
                                                self.mem.set_f32(call_address, -1.3);
                                                call_address += 4;
                                                self.mem.set_f32(call_address, -1.3);
                                                call_address += 4;

                                                self.mem.set_f32(call_address, 1.3);
                                                call_address += 4;
                                                self.mem.set_f32(call_address, -1.3);
                                                call_address += 4;

                                                self.mem.set_f32(call_address, 1.3);
                                                call_address += 4;
                                                self.mem.set_f32(call_address, 1.3);
                                                call_address += 4;

                                                self.mem.set_f32(call_address, -1.3);
                                                call_address += 4;
                                                self.mem.set_f32(call_address, 1.3);
                                                call_address += 4;
                                                {
                                                    self.render.select_num = 0;
                                                }
                                                k = j << 4;
                                                self.select_add(k as u16, call_address - 32);
                                                k += 1;
                                                self.select_add(k as u16, call_address - 24);
                                                k += 1;
                                                self.select_add(k as u16, call_address - 16);
                                                k += 1;
                                                self.select_add(k as u16, call_address - 8);
                                                self.script.script_temp_i += 32;
                                            }
                                        }
                                    }

                                    // Push around later bone frames...
                                    if self.script.script_temp_i != 0 {
                                        k = self.script.script_temp_k;
                                        j = self.script.script_temp_j;
                                        k += 1;
                                        call_address = self.get_frame_pointer(j as u32, k as u16);
                                        while call_address != NULL {
                                            self.mem.set_u32(
                                                call_address,
                                                self.mem.u32(call_address) + self.script.script_temp_i as u32,
                                            );
                                            k += 1;
                                            call_address = self.get_frame_pointer(j as u32, k as u16);
                                        }
                                    }
                                }
                            }
                            SYS_MODELINTERPOLATE => {
                                if m != 0 {
                                    self.render_shadow_reset(j as u32, k as u16);
                                } else {
                                    self.render_interpolate(j as u32, k as u16);
                                }
                            }
                            SYS_MODELCENTER => {
                                self.render_center_frame(j as u32, k as u16, m as u8);
                            }
                            SYS_MODELDETEXTURE => {
                                self.remove_all_tex_vertex(j as u32, k as u16);
                            }
                            SYS_MODELPLOPATSTRING => {
                                self.mem.set_str(
                                    DEBUG_STRING,
                                    &format!(
                                        "SPACE=Plop {:2.2}, {:2.2}, {:2.2} SHIFT=Snap",
                                        self.mem.f32(SELECT_CENTER_XYZ),
                                        self.mem.f32(SELECT_CENTER_XYZ + 4),
                                        self.mem.f32(SELECT_CENTER_XYZ + 8)
                                    ),
                                );
                            }
                            SYS_MODELMARKFRAME => {
                                self.render.render_marked_frame = k as u16;
                            }
                            SYS_MODELCOPYFRAME => {
                                self.render_copy_frame(j as u32, k as u16);
                            }
                            SYS_MODELAUTOSHADOW => {
                                self.render_auto_shadow(j as u32, k as u16, m as u8);
                            }
                            SYS_WATERLAYERSACTIVE => {
                                self.water.water_layers_active = m as u8;
                            }
                            SYS_CARTOONMODE => {
                                self.display.line_mode = m as u8;
                            }
                            SYS_KANJICOPY => {
                                if DEVTOOL {
                                    self.tool.kanji_copy_from = j as u16;
                                }
                            }
                            SYS_KANJIPASTE => {
                                if DEVTOOL && self.display.kanji_data != NULL {
                                    i = self.sdf_read_unsigned_short(self.display.kanji_data) as i32;
                                    if (self.tool.kanji_copy_from as i32) < i && j < i {
                                        // Figure out where copy from is...
                                        call_address = self.display.kanji_data
                                            + self.sdf_read_unsigned_int(
                                                self.display.kanji_data + 2 + ((self.tool.kanji_copy_from as u32) << 2),
                                            );

                                        // Figure out where new one goes...  One we're going to write after...
                                        arg_address = self.display.kanji_data
                                            + self
                                                .sdf_read_unsigned_int(self.display.kanji_data + 2 + ((j as u32) << 2));

                                        // Determine size of copy from...
                                        i = self.mem[call_address] as i32;
                                        self.script.script_temp_i =
                                            self.mem[call_address + ((i as u32) << 1) + 1] as i32;
                                        i = (i << 1) + 1 + self.script.script_temp_i * 3 + 1;

                                        // Figure out where to write...
                                        k = self.mem[arg_address] as i32;
                                        arg_address += ((k as u32) << 1) + 1;
                                        k = self.mem[arg_address] as i32;
                                        arg_address += k as u32 * 3 + 1;

                                        // Add a new offset block...
                                        j += 1;
                                        if self.sdf_insert_data(
                                            self.display.kanji_data + 2 + ((j as u32) << 2),
                                            NULL,
                                            4,
                                        ) {
                                            // Bump back the pointers...
                                            call_address += 4;
                                            arg_address += 4;
                                            if self.tool.kanji_copy_from as i32 >= j {
                                                self.tool.kanji_copy_from += 1;
                                            }

                                            // Fill in the offset...
                                            k = (arg_address - self.display.kanji_data) as i32;
                                            self.sdf_write_unsigned_int(
                                                self.display.kanji_data + 2 + ((j as u32) << 2),
                                                k as u32,
                                            );

                                            // Add the new kanji block...
                                            if self.sdf_insert_data(arg_address, NULL, i) {
                                                // Go through all offsets, bumping them back as needed...
                                                self.script.script_temp_i =
                                                    self.sdf_read_unsigned_short(self.display.kanji_data) as i32 + 1;
                                                for k in 0..self.script.script_temp_i {
                                                    // Find offset for kurrent kanji...
                                                    self.script.script_temp_j = self.sdf_read_unsigned_int(
                                                        self.display.kanji_data + 2 + ((k as u32) << 2),
                                                    )
                                                        as i32;
                                                    if k < j {
                                                        // Comes before added kanji...  Still need to bump back because we added an offset...
                                                        self.script.script_temp_j += 4;
                                                    } else if k > j {
                                                        // Comes after added kanji...  Have to bump back for offset and data...
                                                        self.script.script_temp_j += 4 + i;
                                                    }
                                                    if k == self.tool.kanji_copy_from as i32 {
                                                        call_address =
                                                            self.display.kanji_data + self.script.script_temp_j as u32;
                                                    }
                                                    self.sdf_write_unsigned_int(
                                                        self.display.kanji_data + 2 + ((k as u32) << 2),
                                                        self.script.script_temp_j as u32,
                                                    );
                                                }

                                                // Fill in the new kanji block...
                                                self.mem.copy(arg_address, call_address, i as u32);

                                                // Increase the kanji count...
                                                self.sdf_write_unsigned_short(
                                                    self.display.kanji_data,
                                                    self.script.script_temp_i as u16,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            SYS_KANJIDELETE => {
                                if DEVTOOL && self.display.kanji_data != NULL {
                                    i = self.sdf_read_unsigned_short(self.display.kanji_data) as i32;
                                    if j < i && i > 1 {
                                        // Figure out which one we're deleting...
                                        arg_address = self.display.kanji_data
                                            + self
                                                .sdf_read_unsigned_int(self.display.kanji_data + 2 + ((j as u32) << 2));

                                        // Determine size of deletion...
                                        k = self.mem[arg_address] as i32;
                                        self.script.script_temp_k =
                                            self.mem[arg_address + ((k as u32) << 1) + 1] as i32;
                                        k = (k << 1) + 1 + self.script.script_temp_k * 3 + 1;

                                        // Delete the kanji block...
                                        if self.sdf_insert_data(arg_address, NULL, -k) {
                                            // Delete the offset block...
                                            if self.sdf_insert_data(
                                                self.display.kanji_data + 2 + ((j as u32) << 2),
                                                NULL,
                                                -4,
                                            ) {
                                                // Update the number of kanji...
                                                i -= 1;
                                                self.sdf_write_unsigned_short(self.display.kanji_data, i as u16);

                                                // Go through all offsets, bumping them as needed...
                                                self.script.script_temp_k = k;
                                                for k in 0..i {
                                                    // Find offset for kurrent kanji...
                                                    self.script.script_temp_j = self.sdf_read_unsigned_int(
                                                        self.display.kanji_data + 2 + ((k as u32) << 2),
                                                    )
                                                        as i32;
                                                    if k < j {
                                                        // Comes before deleted kanji...  Still need to bump because we deleted an offset...
                                                        self.script.script_temp_j -= 4;
                                                    } else {
                                                        // Comes after deleted kanji...  Have to bump for offset and data...
                                                        self.script.script_temp_j -= 4 + self.script.script_temp_k;
                                                    }
                                                    self.sdf_write_unsigned_int(
                                                        self.display.kanji_data + 2 + ((k as u32) << 2),
                                                        self.script.script_temp_j as u32,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            SYS_BLOCKKEYBOARD => {
                                self.input.global_block_keyboard_timer = m as u16;
                            }
                            SYS_BILLBOARDACTIVE => {
                                self.render.global_billboard_active = m as u8;
                            }
                            SYS_JOINGAME => {}
                            SYS_STARTGAME => {
                                self.engine.play_game_active = true;
                                log!("INFO:   Starting game");
                                i = 0;
                                while i < MAX_LOCAL_PLAYER {
                                    for j in 0..4i32 {
                                        self.input.player_device_button_pressed[i as usize][j as usize] = false;
                                        self.input.player_device_button_unpressed[i as usize][j as usize] = false;
                                    }
                                    i += 1;
                                }
                            }
                            SYS_LEAVEGAME => {
                                // !!!BAD!!!
                                // !!!BAD!!!  Should probably rework for network...
                                // !!!BAD!!!
                                self.engine.play_game_active = false;
                                self.engine.main_game_active = false;
                                self.engine.pause_active = 0;
                            }
                            SYS_PAUSE => {
                                self.engine.pause_active = m as u8;
                            }
                            SYS_LOCALPLAYER => {
                                // j is the local player number (0-3), m is the character controlled by that player...
                                j &= MAX_LOCAL_PLAYER - 1;
                                self.mem.set_u16(LOCAL_PLAYER_CHARACTER + j as u32 * 2, m as u16);
                                if m < MAX_CHARACTER as i32 {
                                    self.object.main_character_reserve_on[m as usize] = 1;
                                }
                            }
                            SYS_SCREENSHAKE => {
                                // k is the shake amount (1 - 1000), m is the shake timer (60 is 1 second)...
                                j = 0; // Did we find any local players still playin'?
                                i = 0;
                                while i < MAX_LOCAL_PLAYER {
                                    // Is this player active?
                                    if self.input.player_device_type[i as usize] != 0 {
                                        // Find this player's character
                                        if self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2) < MAX_CHARACTER
                                            && self.object.main_character_on
                                                [self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2) as usize]
                                                != 0
                                        {
                                            j = 1;
                                            i = MAX_LOCAL_PLAYER;
                                        }
                                    }
                                    i += 1;
                                }
                                if j != 0 {
                                    e = k as f32 * 0.001;
                                    if e >= self.display.screen_shake_amount || self.display.screen_shake_timer < 1 {
                                        self.display.screen_shake_amount = e;
                                        self.display.screen_shake_timer = m as i16;
                                    }
                                }
                            }
                            SYS_INCLUDEPASSWORD => {}
                            SYS_RANDOMSEED => {
                                // m is the new random seed...
                                self.random.next_random = m as u16;
                            }
                            SYS_MIPMAPACTIVE => {
                                // m is either TRUE or FALSE
                                self.display.mip_map_active = m as u8 & 1;
                            }
                            SYS_WATERTEXTURE => {
                                // j is TRUE for shimmer, FALSE for water...
                                // k is the texture to set (0 to MAX_WATER_FRAME-1)
                                // m is the RGB file
                                if k > -1 && k < MAX_WATER_FRAME as i32 {
                                    if j != 0 {
                                        self.water.texture_shimmer[k as usize] = self.mem.u32(m as u32 + 2);
                                    } else {
                                        self.water.texture_water[k as usize] = self.mem.u32(m as u32 + 2);
                                    }
                                }
                            }
                            SYS_PLAYERCONTROLHANDLED => {
                                log!("ERROR:  SYS_PLAYERCONTROLHANDLED Called...");
                            }
                            SYS_GLOBALSPAWN => {
                                // Sets one of the global_spawn variables...
                                // k is the variable to set...
                                // m is the new value...
                                if k == GLOBAL_SPAWN_OWNER {
                                    self.object.global_spawn_owner = m as u16;
                                }
                                if k == GLOBAL_SPAWN_TARGET {
                                    self.object.global_spawn_target = m as u16;
                                }
                                if k == GLOBAL_SPAWN_TEAM {
                                    self.object.global_spawn_team = m as u8;
                                }
                                if k == GLOBAL_SPAWN_SUBTYPE {
                                    self.object.global_spawn_subtype = m as u8;
                                }
                                if k == GLOBAL_SPAWN_CLASS {
                                    self.object.global_spawn_class = m as u8;
                                }
                            }
                            SYS_GLOBALATTACKSPIN => {
                                // Sets the global attack spin...
                                // m is the new value...
                                self.damage.global_attack_spin = m as u16;
                            }
                            SYS_GLOBALATTACKER => {
                                // Sets the global attacker...
                                // m is the new value...
                                self.damage.global_attacker = m as u16;
                            }
                            SYS_CURRENTITEM => {
                                // Sets the current item to a specific value...  Used to prevent conditional item problem in
                                // windows (click items get renumbered if something like a button is only present sometimes,
                                // can be weird...)
                                // m is the new value...
                                self.script.current_object_item = m as u16;
                            }
                            SYS_ITEMREGISTRYCLEAR => {
                                // Clears all item types from the item registry...
                                self.item_type_setup();
                            }
                            SYS_ITEMREGISTRYSCRIPT => {
                                // Registers a new item's script...
                                // j is the item type index number...
                                // m is the script file (.RUN)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_script[j as usize] = m as u32;
                            }
                            SYS_ITEMREGISTRYICON => {
                                // Registers a new item's icon...
                                // j is the item type index number...
                                // m is the image file (.RGB)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_icon[j as usize] = m as u32;
                            }
                            SYS_ITEMREGISTRYOVERLAY => {
                                // Registers a new item's icon overlay...
                                // j is the item type index number...
                                // m is the image file (.RGB)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_overlay[j as usize] = m as u32;
                            }
                            SYS_ITEMREGISTRYPRICE => {
                                // Registers a new item's shop price...
                                // j is the item type index number...
                                // m is the price (signed short)
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_price[j as usize] = m as i16;
                            }
                            SYS_ITEMREGISTRYFLAGS => {
                                // Registers a new item's flags...
                                // j is the item type index number...
                                // m is the flags (16 bits)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_flags[j as usize] = m as u16;
                            }
                            SYS_ITEMREGISTRYSTR => {
                                // Registers a new item's minimum strength requirement...
                                // j is the item type index number...
                                // m is the requirement (8 bits)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_str[j as usize] = m as u8;
                            }
                            SYS_ITEMREGISTRYDEX => {
                                // Registers a new item's minimum dexterity requirement...
                                // j is the item type index number...
                                // m is the requirement (8 bits)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_dex[j as usize] = m as u8;
                            }
                            SYS_ITEMREGISTRYINT => {
                                // Registers a new item's minimum intelligence requirement...
                                // j is the item type index number...
                                // m is the requirement (8 bits)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_int[j as usize] = m as u8;
                            }
                            SYS_ITEMREGISTRYMANA => {
                                // Registers a new item's minimum manamax requirement...
                                // j is the item type index number...
                                // m is the requirement (8 bits)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_mana[j as usize] = m as u8;
                            }
                            SYS_ITEMREGISTRYAMMO => {
                                // Registers a new item's ammo number (displayed over top the item's icon)...
                                // j is the item type index number...
                                // m is the number to display (8 bits)...
                                j %= MAX_ITEM_TYPE;
                                self.item.item_type_ammo[j as usize] = m as u8;
                            }
                            SYS_WEAPONGRIP => {
                                // Sets the grip (left or right) for the weapon setup call (& weaponframeevent)...
                                // m is the grip (MODEL_LEFT_FILE or MODEL_RIGHT_FILE or MODEL_LEFT2_FILE or MODEL_RIGHT2_FILE)
                                self.item.weapon_setup_grip = m as u16;
                            }
                            SYS_WEAPONMODELSETUP => {
                                // Calls the ModelSetup callback for the given weapon...
                                self.item.global_item_index = self.mem[self.script.current_object_data
                                    + ((((self.item.weapon_setup_grip as i32 - MODEL_LEFT_FILE) / 24) as u32 & 3)
                                        + 242)] as u16;
                                i = self.item.global_item_index as i32;

                                // Clear out the current ModelAssign() thing...
                                self.mem
                                    .set_u32(self.script.current_object_data + self.item.weapon_setup_grip as u32, 0);

                                // Now call that item type's ModelSetup() function...
                                if self.item.item_type_script[i as usize] != NULL {
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(
                                        self.item.item_type_script[i as usize],
                                        FAST_FUNCTION_MODELSETUP,
                                        self.script.current_object_data,
                                    );
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                            }
                            SYS_WEAPONEVENT => {
                                // Calls the Event() callback for the given weapon...
                                i = self.mem[self.script.current_object_data
                                    + ((((self.item.weapon_setup_grip as i32 - MODEL_LEFT_FILE) / 24) as u32 & 3)
                                        + 242)] as i32;

                                // Now call that item type's Event() function...
                                if self.item.item_type_script[i as usize] != NULL {
                                    self.item.global_item_index = i as u16;
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(
                                        self.item.item_type_script[i as usize],
                                        FAST_FUNCTION_EVENT,
                                        self.script.current_object_data,
                                    );
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                            }
                            SYS_WEAPONFRAMEEVENT => {
                                // Calls the FrameEvent() callback for the given weapon...
                                i = self.mem[self.script.current_object_data
                                    + ((((self.item.weapon_setup_grip as i32 - MODEL_LEFT_FILE) / 24) as u32 & 3)
                                        + 242)] as i32;

                                // Now call that item type's FrameEvent() function...
                                if self.item.item_type_script[i as usize] != NULL {
                                    self.item.global_item_index = i as u16;
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(
                                        self.item.item_type_script[i as usize],
                                        FAST_FUNCTION_FRAMEEVENT,
                                        self.script.current_object_data,
                                    );
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                            }
                            SYS_WEAPONUNPRESSED => {
                                // Calls the Unpressed() callback for the given weapon...
                                i = self.mem[self.script.current_object_data
                                    + ((((self.item.weapon_setup_grip as i32 - MODEL_LEFT_FILE) / 24) as u32 & 3)
                                        + 242)] as i32;

                                // Now call that item type's Unpressed() function...
                                if self.item.item_type_script[i as usize] != NULL {
                                    self.item.global_item_index = i as u16;
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(
                                        self.item.item_type_script[i as usize],
                                        FAST_FUNCTION_UNPRESSED,
                                        self.script.current_object_data,
                                    );
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                            }
                            SYS_CHARFASTFUNCTION => {
                                // A generic way of calling any of the FAST_FUNCTION_ type of things, for any character...
                                // j is the character index (0-MAX_CHARACTER-1)
                                // m is the FAST_FUNCTION_ number thing
                                self.script.fast_function_found = 0;
                                if j > -1 && j < MAX_CHARACTER as i32 {
                                    m &= 254;
                                    if m < MAX_FAST_FUNCTION << 1 {
                                        call_address = self.script.current_object_data;
                                        self.script.script_temp_i = self.script.current_object_item as i32;
                                        self.script.looking_for_fast_function = true;
                                        self.fast_run_script(
                                            self.object.main_character_script_start[j as usize],
                                            m as u32,
                                            character_ptr(j as u32),
                                        );
                                        self.script.current_object_data = call_address;
                                        self.script.current_object_item = self.script.script_temp_i as u16;
                                    }
                                }
                            }
                            SYS_FASTANDUGLY => {
                                // Turns on/off bilinear filtering and stuff...
                                self.display.fast_and_ugly_active = m as u8;
                            }
                            SYS_DEFENSERATING => {
                                // Accumulates a global defense rating in one of several damage type categories...
                                // k is the damage type
                                // m is the defense amount
                                self.damage.global_defense_rating[(k % MAX_DAMAGE_TYPE) as usize] += m as i8;
                            }
                            SYS_CLEARDEFENSERATING => {
                                // Clears out the accumulated defense ratings...
                                for m in 0..MAX_DAMAGE_TYPE {
                                    self.damage.global_defense_rating[m as usize] = 0;
                                }
                            }
                            SYS_ITEMDEFENSERATING => {
                                // Calls the DefenseRating() function for a given item type...
                                // m is the item type
                                if self.item.item_type_script[(m & 255) as usize] != NULL {
                                    self.item.global_item_index = m as u16;
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(
                                        self.item.item_type_script[(m & 255) as usize],
                                        FAST_FUNCTION_DEFENSERATING,
                                        self.script.current_object_data,
                                    );
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                            }
                            SYS_CAMERAANGLE => {}
                            SYS_STARTFADE => {
                                // Starts one of the special screen fades...
                                // k is the fade type...
                                // m is the color
                                self.mem[COLOR_TEMP] = (m >> 16) as u8;
                                self.mem[COLOR_TEMP + 1] = (m >> 8) as u8;
                                self.mem[COLOR_TEMP + 2] = m as u8;
                                self.mem[COLOR_TEMP + 3] = 255;
                                if k == 255 {
                                    // Special for camera...
                                    self.display_start_fade(FADE_TYPE_FULL, FADE_OUT * 16, 200.0, 150.0, COLOR_TEMP);
                                } else {
                                    self.display_start_fade(k as u8, FADE_OUT, 200.0, 150.0, COLOR_TEMP);
                                }
                            }
                            SYS_ROOMUNCOMPRESS => {
                                // Loads the specified room into the roombuffer...
                                // j is the SRF file for the room layout
                                // k is the DDD file for walls & pillars
                                // m is the map room number (or -1 to force all doors to spawn for test room)...
                                if m > -1 && m < self.map.num_map_room as i32 {
                                    // Actual room...
                                    self.room_uncompress(
                                        j as u32,
                                        self.common.roombuffer,
                                        k as u32,
                                        self.mem.u16(MAP_ROOM_DATA + m as u32 * 40 + 8),
                                        MAP_ROOM_DATA + m as u32 * 40 + 24,
                                        MAP_ROOM_DATA + m as u32 * 40 + 32,
                                        self.mem[MAP_ROOM_DATA + m as u32 * 40 + 30],
                                        self.mem[MAP_ROOM_DATA + m as u32 * 40 + 10] as u16,
                                        self.mem[MAP_ROOM_DATA + m as u32 * 40 + 10] as u16,
                                    );
                                } else {
                                    // Test room...
                                    self.room_uncompress(
                                        j as u32,
                                        self.common.roombuffer,
                                        k as u32,
                                        0,
                                        NULL,
                                        NULL,
                                        0,
                                        0,
                                        self.room.global_room_active_group,
                                    );
                                }
                                arg_address = self.script.current_object_data; // Backup...
                                j = self.script.current_object_item as i32; // Backup...
                                self.character_update_all();
                                self.script.current_object_data = arg_address;
                                self.script.current_object_item = j as u16;
                                self.room.global_room_changed = true;
                                self.common.main_timer_length = 32; // Reset the timer to do a few frames...
                            }
                            SYS_ROOMPLOPATSTRING => {
                                self.mem.set_str(
                                    NAME_STRING,
                                    &format!(
                                        "{:3.2}, {:3.2}, {:3.2}",
                                        self.mem.f32(SELECT_CENTER_XYZ),
                                        self.mem.f32(SELECT_CENTER_XYZ + 4),
                                        self.mem.f32(SELECT_CENTER_XYZ + 8)
                                    ),
                                );
                            }
                            SYS_ROOMSELECT => {
                                if j == SELECT_CONNECTED {
                                    self.render.selection_close_type = BORDER_SPECIAL_SELECT_CONNECTED;
                                } else if j == SELECT_INVERT {
                                    self.render.selection_close_type = BORDER_SPECIAL_SELECT_INVERT;
                                } else if j == SELECT_ALL {
                                    if m != 0 {
                                        self.render.selection_close_type = BORDER_SPECIAL_SELECT_ALL;
                                    } else {
                                        {
                                            self.room.room_select_num = 0;
                                        }
                                    }
                                }
                            }
                            SYS_ROOMPLOPVERTEX => {
                                // j is the file, m is TRUE if you want the vertex to be selected after being plop'd...
                                self.room_srf_add_vertex(
                                    j as u32,
                                    self.mem.f32(SELECT_CENTER_XYZ),
                                    self.mem.f32(SELECT_CENTER_XYZ + 4),
                                    self.mem.f32(SELECT_CENTER_XYZ + 8),
                                    m as u8,
                                );
                            }
                            SYS_ROOMDELETEVERTEX => {
                                if self.room.room_select_num > 0 {
                                    i = 50000;
                                    while i > 0 {
                                        i -= 1;
                                        if self.room_select_inlist(i as u16) {
                                            self.room_srf_delete_vertex(j as u32, i as u16);
                                        }
                                    }
                                    self.room.room_select_num = 0;
                                    self.room_srf_autotexture(j as u32);
                                }
                            }
                            SYS_ROOMWELDVERTICES => {
                                self.room_srf_weld_selected_vertices(j as u32);
                            }
                            SYS_ROOMCLEAREXTERIORWALL => {
                                self.room_srf_clear_exterior(j as u32, 0, true);
                            }
                            SYS_ROOMPLOPEXTERIORWALL => {
                                if self.room.room_select_num > 0 {
                                    k = self.room.room_select_list[self.room.room_select_num as usize - 1] as i32;
                                    self.room_srf_add_next_exterior_wall(j as u32, k as u16);
                                    self.room_srf_minimap_build(j as u32);
                                }
                            }
                            SYS_ROOMEXTERIORWALLFLAGS => {
                                // j is pointer to srf data, m is new flag data...
                                if self.room.room_select_num > 1 {
                                    i = self.room.room_select_list[self.room.room_select_num as usize - 2] as i32;
                                    k = self.room.room_select_list[self.room.room_select_num as usize - 1] as i32;
                                    self.room_srf_exterior_wall_flags(j as u32, i as u16, k as u16, true, m as u8);
                                }
                            }
                            SYS_ROOMPLOPWAYPOINT => {
                                self.room_srf_add_waypoint(
                                    j as u32,
                                    self.mem.f32(SELECT_CENTER_XYZ),
                                    self.mem.f32(SELECT_CENTER_XYZ + 4),
                                );
                            }
                            SYS_ROOMDELETEWAYPOINT => {
                                if self.room.room_select_num > 0 {
                                    i = 50000;
                                    while i > 0 {
                                        i -= 1;
                                        if self.room_select_inlist(i as u16) {
                                            self.room_srf_delete_waypoint(j as u32, i as u8);
                                        }
                                    }
                                    self.room.room_select_num = 0;
                                }
                            }
                            SYS_ROOMLINKWAYPOINT => {
                                if self.room.room_select_num == 2 {
                                    self.room_srf_link_waypoint(
                                        j as u32,
                                        self.room.room_select_list[0] as u8,
                                        self.room.room_select_list[1] as u8,
                                    );
                                    self.room.room_select_num = 0;
                                }
                            }
                            SYS_ROOMUNLINKWAYPOINT => {
                                if self.room.room_select_num == 2 {
                                    self.room_srf_unlink_waypoint(
                                        j as u32,
                                        self.room.room_select_list[0] as u8,
                                        self.room.room_select_list[1] as u8,
                                    );
                                    self.room.room_select_num = 0;
                                }
                            }
                            SYS_ROOMDELETEBRIDGE => {
                                if self.room.room_select_num > 0 {
                                    self.room_srf_delete_bridge(j as u32, (self.room.room_select_list[0] >> 1) as u8);
                                    self.room.room_select_num = 0;
                                }
                            }
                            SYS_ROOMPLOPTRIANGLE => {
                                if self.room.room_select_num > 2 {
                                    self.room_srf_add_texture_triangle(
                                        j as u32,
                                        k as u8,
                                        self.room.room_select_list[0],
                                        self.room.room_select_list[1],
                                        self.room.room_select_list[2],
                                        NULL,
                                        NULL,
                                        NULL,
                                    );
                                    self.room.room_select_num = 0;
                                    self.room_srf_autotexture(j as u32);
                                }
                            }
                            SYS_ROOMPLOPFAN => {
                                if self.room.room_select_num > 2 {
                                    self.room_srf_add_texture_triangle(
                                        j as u32,
                                        k as u8,
                                        self.room.room_select_list[0],
                                        self.room.room_select_list[1],
                                        self.room.room_select_list[2],
                                        NULL,
                                        NULL,
                                        NULL,
                                    );
                                    i = self.room.room_select_list[0] as i32;
                                    k = self.mem.u32(ROOM_SELECT_DATA) as i32;

                                    self.script.script_temp_i = self.room.room_select_list[2] as i32;
                                    self.script.script_temp_k = self.mem.u32(ROOM_SELECT_DATA + 8) as i32;

                                    self.room.room_select_num = 0;
                                    self.room_srf_autotexture(j as u32);
                                    self.room_select_add(i as u16, k as u32, 3);
                                    self.room_select_add(
                                        self.script.script_temp_i as u16,
                                        self.script.script_temp_k as u32,
                                        3,
                                    );
                                }
                            }
                            SYS_ROOMDELETETRIANGLE => {
                                if self.room.room_select_num > 2 {
                                    self.room_srf_delete_triangle(
                                        j as u32,
                                        self.room.room_select_list[0],
                                        self.room.room_select_list[1],
                                        self.room.room_select_list[2],
                                    );
                                    self.room.room_select_num = 0;
                                    self.room_srf_autotexture(j as u32);
                                }
                            }
                            SYS_ROOMGROUP => {
                                if k == 0 {
                                    self.room_group_set(j as u32, m as u16);
                                } else if k == 1 {
                                    self.room_group_add(j as u32, false);
                                } else if k == 2 {
                                    self.room_group_add(j as u32, true);
                                }
                            }
                            SYS_ROOMOBJECT => {
                                if k == 0 {
                                    self.room_object_set(j as u32, m as u16);
                                } else if k == 1 {
                                    self.room_object_add(j as u32, false);
                                } else if k == 2 {
                                    self.room_object_add(j as u32, true);
                                }
                            }
                            SYS_ROOMAUTOTEXTURE => {
                                self.room_srf_autotexture(j as u32);
                            }
                            SYS_ROOMAUTOTRIM => {
                                if m == 1 {
                                    // 1 is used to define the length of the wall...
                                    self.room.autotrim_length = 0.0;
                                    self.room.autotrim_offset = 0.0;
                                    self.room.autotrim_scaling = WALL_TEXTURE_SCALE;
                                    if self.room.room_select_num > 1 {
                                        for k in 0..self.room.room_select_num as i32 {
                                            j = (k + 1) % self.room.room_select_num as i32;
                                            e = self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12)
                                                - self.mem.f32(ROOM_SELECT_XYZ + k as u32 * 12);
                                            f = self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 4)
                                                - self.mem.f32(ROOM_SELECT_XYZ + k as u32 * 12 + 4);
                                            self.room.autotrim_length += sqrt(e * e + f * f);
                                        }
                                        if self.room.autotrim_length > 0.0 {
                                            self.room.autotrim_scaling =
                                                (self.room.autotrim_length * WALL_TEXTURE_SCALE) as i32 as f32
                                                    / (self.room.autotrim_length * WALL_TEXTURE_SCALE);
                                            self.room.autotrim_scaling *= WALL_TEXTURE_SCALE;
                                        }
                                    }
                                    self.mem.set_str(
                                        DEBUG_STRING,
                                        &format!("Autotrim length == {:.6}", self.room.autotrim_length),
                                    );
                                } else if m == 5 {
                                    // 5 is used to do the autotrim...
                                    self.room_srf_autotrim(j as u32);
                                } else if m > 1 {
                                    // 2, 3 and 4 are used to set markers...
                                    self.room.room_autotrim_select_count[m as usize - 2] = self.room.room_select_num;
                                }
                            }
                            SYS_ROOMTEXTUREFLAGS => {
                                // j is the srf file, k is the texture (0-31), m is the new value for the flags...
                                self.room_srf_textureflags(j as u32, k as u8, true, m as u8);
                            }
                            SYS_ROOMHARDPLOPPER => {
                                // j is the srf file, k is the width/normalization/other info (size in lower 8 bits) (normalization flag in bit 8 (256)) (base vertex ledge flag in bit 9 (512)) (randomize ledge flag in bit 10 (1024)) (ledge height in bits 11,12,13,14,15), m is the hard plopper type (0==fence, 1==stairs)
                                self.room_srf_hardplopper(
                                    j as u32,
                                    k as u8,
                                    (k >> 8) as u8 & 1,
                                    m as u8,
                                    (k >> 9) as u8 & 1,
                                    (k >> 10) as u8 & 1,
                                    ((k >> 11) as u8 & 31) + 2,
                                );
                            }
                            SYS_ROOMCOPYPASTE => {
                                // j is the srf file, m is TRUE for paste (copy otherwise)...
                                if m != 0 {
                                    self.room_srf_paste(j as u32);
                                } else {
                                    self.room_srf_copy(j as u32);
                                }
                            }
                            SYS_MOUSETEXT => {
                                // m is a pointer to a text string...
                                self.mem.strcpy(MOUSE_TEXT, m as u32);
                            }
                            SYS_BUMPABORT => {
                                // Stops the hard coded collision stuff after a collision event...
                                self.render.global_bump_abort = true;
                            }
                            SYS_MODELAUTOVERTEX => {
                                // Sets the shadow vertex to apply the auto shadow for...  (for modeler...)
                                // m is the vertex (255 for all)...
                                self.render.global_autoshadow_vertex = m as u8;
                            }
                            SYS_ITEMINDEX => {
                                // Sets the index of the item that the current script is for...
                                // Used to figure out if weapons & armor are enchanted variants of main type...
                                self.item.global_item_index = m as u8 as u16;
                            }
                            SYS_WEAPONREFRESHXYZ => {
                                // Finds a random XYZ location at which to spawn an enchantment effect
                                // particle.  Should only be called during a weapon item's Refresh() function...
                                self.item.weapon_refresh_xyz[X] = 0.0;
                                self.item.weapon_refresh_xyz[Y] = 0.0;
                                self.item.weapon_refresh_xyz[Z] = -500.0;

                                if self.script.current_object_data >= character_ptr(0)
                                    && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                                {
                                    i = (self.script.current_object_data - character_ptr(0)) as i32 / CHARACTER_SIZE;
                                    i &= MAX_CHARACTER as i32 - 1;
                                    self.item_find_random_xyz(i as u16, self.item.global_item_bone_name);
                                }
                            }
                            SYS_WEAPONREFRESHFLASH => {
                                // Alters the color of the current character's weapon slot, so that it flashes...
                                // Should only be called during a weapon item's Refresh() function...
                                // j is the first color...
                                // k is the second color...
                                // m is the number of clock ticks for a full color cycle...
                                if self.item.global_item_bone_name == LEFT_BONE
                                    || self.item.global_item_bone_name == RIGHT_BONE
                                {
                                    arg_address = self.script.current_object_data
                                        + self.item.global_item_bone_name as u32 * 24
                                        + 516;
                                    if m > 0 {
                                        // Flashing color
                                        e = self.common.sine_table[((((self.engine.main_game_frame % m as u32) << 12)
                                            / m as u32)
                                            & 4095)
                                            as usize];
                                        e = (e + 1.0) * 0.5; // Should now range from 0.0 to 1.0...
                                        f = 1.0 - e;
                                        m = ((j & 255) as f32 * e) as i32 as u8 as i32
                                            + ((k & 255) as f32 * f) as i32 as u8 as i32;
                                        m |= (((j >> 8 & 255) as f32 * e) as i32 as u8 as i32
                                            + ((k >> 8 & 255) as f32 * f) as i32 as u8 as i32)
                                            << 8;
                                        m |= (((j >> 16 & 255) as f32 * e) as i32 as u8 as i32
                                            + ((k >> 16 & 255) as f32 * f) as i32 as u8 as i32)
                                            << 16;
                                        self.mem.set_i32(arg_address, m);
                                    } else {
                                        // Single color
                                        self.mem.set_i32(arg_address, j);
                                    }
                                }
                            }
                            SYS_FASTFUNCTION => {
                                // A generic way of calling any of the FAST_FUNCTION_ type of things, for any script...
                                // j is the object data (ie. self, target, etc.)
                                // k is the script file start (ie. "FILE:MAPGEN.RUN")
                                // m is the FAST_FUNCTION_ number thing (ie. FAST_FUNCTION_SETUP)
                                m &= 254;
                                self.script.fast_function_found = 0;
                                if m < MAX_FAST_FUNCTION << 1 && j as u32 != NULL && k as u32 != NULL {
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.script.looking_for_fast_function = true;
                                    self.fast_run_script(k as u32, m as u32, j as u32);
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                            }
                            SYS_KEEPITEM => {
                                // m is the new value of the global variable...
                                self.script.global_keep_item = m;
                            }
                            SYS_MAKEINPUTACTIVE => {
                                // Makes the last WindowInput the active one...
                                self.input.last_input_object = self.script.current_object_data;
                                self.input.last_input_item = self.script.current_object_item - 1;
                                {
                                    self.input.key_buffer_read = 0;
                                    self.input.key_buffer_write = 0;
                                }
                            }
                            SYS_GNOMIFYVECTOR => {
                                // Sets the g'nomify working direction between two joints on a model...  m has both joints stacked in it...
                                self.script.script_temp_i = (m as u32 as u16) as i32; // joint one (start of vector)
                                self.script.script_temp_j = (m as u32 >> 16) as u16 as i32; // joint two (end of vector)
                                self.render_gnomify_working_direction(
                                    j as u32,
                                    k as u16,
                                    self.script.script_temp_i as u16,
                                    self.script.script_temp_j as u16,
                                );
                            }
                            SYS_GNOMIFYJOINT => {
                                // Moves a joint around by a specified amount...  m has joint number and percentage stacked in it...
                                self.script.script_temp_i = (m as u32 as u16) as i32; // joint number
                                self.script.script_temp_j = (m as u32 >> 16) as u16 as i32; // percentage
                                self.render_gnomify_affect_joint(
                                    j as u32,
                                    k as u16,
                                    self.script.script_temp_i as u16,
                                    self.script.script_temp_j as u8,
                                );
                            }
                            SYS_JOINTFROMVERTEX => {
                                // Moves a joint to the location of a vertex...  Assumes last joint and last vertex are used...
                                self.render_joint_from_vertex_location(j as u32, k as u16);
                            }
                            SYS_MESSAGESIZE => {
                                // Sets the number of characters across that should be printed in the message window...
                                self.message.message_size = m as u16;
                            }
                            SYS_LASTINPUTCURSORPOS => {
                                // Funky thing to manually adjust the cursor position for an input window (for scrolling typer-inner of message window)
                                self.input.last_input_cursor_pos = m as i8 as i32;
                            }
                            SYS_MESSAGERESET => {
                                // Clears out all of the messages in the message window...
                                self.message_reset();
                            }
                            SYS_FASTFUNCTIONFOUND => {
                                // m is either TRUE or FALSE...
                                self.script.fast_function_found = m as u8;
                            }
                            SYS_INPUTACTIVE => {
                                // Sets the input active timer...
                                self.input.input_active = m as u8;
                            }
                            SYS_LOCALPLAYERINPUT => {
                                // Turns local player input on or off temporarily...  Used for joystick inventory access...
                                // j is the local player number (0-3), m is TRUE to turn input on, FALSE to turn it off...
                                j &= MAX_LOCAL_PLAYER - 1;
                                self.input.player_device_controls_active[j as usize] = m as u8;
                            }
                            SYS_SANDTEXTURE => {
                                // m is the RGB file
                                self.water.texture_sand = self.mem.u32(m as u32 + 2);
                            }
                            SYS_PAYINGCUSTOMER => {
                                // m is either TRUE or FALSE
                                self.engine.paying_customer = m as u8;
                            }
                            SYS_FILESETFLAG => {
                                // j is the file name string (like "WROOMER.SRC" or something)
                                // m is the flag to set (like SDF_FLAG_WAS_UPDATED or something)
                                self.sdf_flag_set(j as u32, m as u8);
                            }
                            SYS_ENCHANTCURSOR => {
                                // This function is called by an enchantment item script to setup the mouse
                                // cursor for picking the enchantment's target...  If the character using
                                // this script is an AI, then the character's self.target is used as the
                                // target for the spell and it is cast right away...  m should be the
                                // pointer to the casting character's data...  j and k are usually 0 and 0,
                                // but if they are set, j specifies the target's index and k specifies the
                                // target's item and the spell is cast right away (used that way in WSTATUS.SRC)...
                                i = MAX_CHARACTER as i32;
                                if m != 0 {
                                    if j == 0 && k == 0 {
                                        // Using normal call when spell is first used...
                                        k = 0;
                                        while k < MAX_LOCAL_PLAYER {
                                            if self.input.player_device_type[k as usize] != 0
                                                && self.mem.u16(LOCAL_PLAYER_CHARACTER + k as u32 * 2) < MAX_CHARACTER
                                            {
                                                if character_ptr(
                                                    self.mem.u16(LOCAL_PLAYER_CHARACTER + k as u32 * 2) as u32
                                                ) == m as u32
                                                {
                                                    if self.mem.u16(m as u32 + 176) == 0 {
                                                        i = self.mem.u16(LOCAL_PLAYER_CHARACTER + k as u32 * 2) as i32;
                                                        k = MAX_LOCAL_PLAYER;
                                                    }
                                                } else {
                                                    // Check for local helper...
                                                    if self.mem.u16(m as u32 + 76)
                                                        == self.mem.u16(LOCAL_PLAYER_CHARACTER + k as u32 * 2)
                                                    {
                                                        // The given character data is owned by this player (k)...
                                                        i = (m as u32 - character_ptr(0)) as i32 / CHARACTER_SIZE;
                                                        k = MAX_LOCAL_PLAYER;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                        if i < MAX_CHARACTER as i32 {
                                            // The given pointer is a reference to a local player's character data...
                                            if self.script.enchant_cursor_active
                                                && self.script.enchant_cursor_character == i as u16
                                                && self.script.enchant_cursor_itemindex == self.item.global_item_index
                                            {
                                                // Enchant mode was active and same player tried to do it again...  That means they changed
                                                // their mind and don't really want an enchantment after all...
                                                self.script.enchant_cursor_active = false;
                                            } else {
                                                // Remember who's calling for the enchantment...
                                                self.script.enchant_cursor_active = true;
                                                self.script.enchant_cursor_character = i as u16;
                                                self.script.enchant_cursor_itemindex = self.item.global_item_index;
                                            }
                                        } else {
                                            // The given pointer is a reference to a non-player-character's data...
                                            // Use the AI's self.target as the target and use right away...
                                            if m as u32 >= character_ptr(0)
                                                && (m as u32) <= character_ptr(MAX_CHARACTER as u32 - 1)
                                            {
                                                self.script.script_temp_i = self.script.enchant_cursor_character as i32;
                                                self.script.script_temp_j = self.script.enchant_cursor_itemindex as i32;
                                                self.script.enchant_cursor_character =
                                                    ((m as u32 - character_ptr(0)) as i32 / CHARACTER_SIZE) as u16;
                                                self.script.enchant_cursor_character &= MAX_CHARACTER - 1;
                                                self.script.enchant_cursor_itemindex = self.item.global_item_index;
                                                self.script.enchant_cursor_target = self.mem.u16(m as u32 + 62);
                                                self.script.enchant_cursor_target_item = 0;
                                                self.call_enchantment_function();
                                                self.script.enchant_cursor_itemindex = self.script.script_temp_j as u16;
                                                self.script.enchant_cursor_character = self.script.script_temp_i as u16;
                                            }
                                        }
                                    } else {
                                        // WSTATUS style call to select an inventory item...
                                        if self.script.enchant_cursor_active {
                                            self.script.enchant_cursor_target = j as u16;
                                            self.script.enchant_cursor_target_item = k as u8;
                                            self.call_enchantment_function();
                                            if self.script.return_int != 0 {
                                                // Revert to normal cursor if EnchantUsage() returns TRUE
                                                self.script.enchant_cursor_active = false;
                                            }
                                            self.input.mouse_pressed[BUTTON0] = false;
                                        }
                                    }
                                }
                            }
                            SYS_FLIPPAN => {
                                // Used to tell the sound routines whether the left & right speakers are
                                // backwards or not...  If m is TRUE, they're backwards...
                                self.sound.sound_flip_pan = m as u8;
                            }
                            SYS_MAPCLEAR => {
                                // Clears the map of all rooms...
                                self.map_clear();
                            }
                            SYS_MAPROOM => {
                                // Used to add a room to the map...  Called several times to specify all the parameters...
                                // k is the parameter to set, m is its value...
                                if k == MAP_ROOM_SRF {
                                    self.map.map_add_srf_file = m as u32;
                                }
                                if k == MAP_ROOM_X {
                                    self.map.map_add_x = m as f32;
                                }
                                if k == MAP_ROOM_Y {
                                    self.map.map_add_y = m as f32;
                                }
                                if k == MAP_ROOM_ROTATION {
                                    self.map.map_add_rotation = m as u16;
                                }
                                if k == MAP_ROOM_SEED {
                                    self.map.map_add_seed = m as u8;
                                }
                                if k == MAP_ROOM_TWSET {
                                    self.map.map_add_twset = m as u8;
                                }
                                if k == MAP_ROOM_LEVEL {
                                    self.map.map_add_level = m as u8;
                                }
                                if k == MAP_ROOM_FLAGS {
                                    self.map.map_add_flags = m as u8;
                                }
                                if k == MAP_ROOM_DIFFICULTY {
                                    self.map.map_add_difficulty = m as u8;
                                }
                                if k == MAP_ROOM_AREA {
                                    self.map.map_add_area = m as u8;
                                }
                                if k == MAP_ROOM_FROM_ROOM {
                                    self.map.map_add_from_room = m as u16;
                                }
                                if k == MAP_ROOM_MULTI_CONNECT {
                                    self.map.map_add_multi_connect = m as u8;
                                }
                                if k == MAP_ROOM_CURRENT {
                                    self.map.map_current_room = m as u16;
                                }
                                if k == MAP_ROOM_DOOR_PUSHBACK {
                                    self.map.map_room_door_pushback = m as f32 * 0.01;
                                }
                                if k == MAP_ROOM_LAST_TOWN {
                                    self.map.map_last_town_room = m as u16;
                                }
                                if k == MAP_ROOM_REMOVE {
                                    // Remove the last room added...
                                    self.map_remove_room();
                                }
                                if k == MAP_ROOM_UPDATE_FLAGS {
                                    // Hrmmm...  Here we're actually modifying room data, instead of
                                    // buffering it for later...  j is our room number...
                                    if j < self.map.num_map_room as i32 {
                                        self.mem[MAP_ROOM_DATA + j as u32 * 40 + 13] = m as u8;
                                    }
                                }
                                if k == MAP_ROOM_ADD {
                                    self.map_add_room(
                                        self.map.map_add_srf_file,
                                        self.map.map_add_x,
                                        self.map.map_add_y,
                                        self.map.map_add_rotation,
                                        self.map.map_add_seed,
                                        self.map.map_add_twset,
                                        self.map.map_add_level,
                                        self.map.map_add_flags,
                                        self.map.map_add_difficulty,
                                        self.map.map_add_area,
                                        self.map.map_add_from_room,
                                        self.map.map_add_multi_connect,
                                    );
                                }
                            }
                            SYS_MAPAUTOMAPPRIME => {
                                // Generates a list of rooms to draw for the automap...  j is the camera x position, k is
                                // the camera y position, m is the current level...
                                self.map_automap_prime(j as f32, k as f32, m as u8, 800.0);
                            }
                            SYS_MAPAUTOMAPDRAW => {
                                // Draws all of the rooms for the automap...  Equivalent to calling Window3DRoom() many times,
                                // so make sure camera location & everything are specified first...
                                self.map_automap_draw();
                            }
                            SYS_MAPOBJECTRECORD => {
                                // Records which room objects have been poof'd
                                if self.map.map_current_room < self.map.num_map_room {
                                    for j in 0..8i32 {
                                        self.mem
                                            [MAP_ROOM_DATA + self.map.map_current_room as u32 * 40 + (32 + j as u32)] =
                                            255;
                                    }
                                    for j in 0..MAX_CHARACTER as i32 {
                                        if self.object.main_character_on[j as usize] != 0 {
                                            k = self.mem[character_ptr(j as u32) + 249] as i32;
                                            if k < 64 {
                                                opcode = 0;
                                                for m in 0..MAX_LOCAL_PLAYER {
                                                    opcode = (opcode != 0
                                                        || self.mem.u16(character_ptr(j as u32) + 76)
                                                            == self.mem.u16(LOCAL_PLAYER_CHARACTER + m as u32 * 2))
                                                        as u8;
                                                }
                                                if self.mem[character_ptr(j as u32) + 78] == TEAM_GOOD && opcode != 0 {
                                                } else {
                                                    self.mem[MAP_ROOM_DATA
                                                        + self.map.map_current_room as u32 * 40
                                                        + (32 + (k >> 3) as u32)] &= 255 - (1 << (k & 7)) as u8;
                                                    self.mem[character_ptr(j as u32) + 249] = 255;
                                                }
                                            }
                                        }
                                    }
                                    for _j in 0..8i32 {}
                                }
                            }
                            SYS_MAPOBJECTDEFEATED => {
                                // m is the character to remove from map...  Usually not needed, unless it's to be removed without poofing (or poof comes later)...
                                if m < MAX_CHARACTER as i32 && m >= 0 {
                                    self.mem[character_ptr(m as u32) + 249] = 255;
                                }
                            }
                            SYS_MAPDOOROPEN => {
                                // Used to make the map remember that a door is open...
                                // m is the door number...
                                if self.map.map_current_room < self.map.num_map_room && (0..5).contains(&m) {
                                    self.mem[MAP_ROOM_DATA + self.map.map_current_room as u32 * 40 + 29] |=
                                        (1 << m) as u8;
                                    j = self.mem.u16(
                                        MAP_ROOM_DATA + self.map.map_current_room as u32 * 40 + 14 + ((m as u32) << 1),
                                    ) as i32; // The next room...
                                    if j < self.map.num_map_room as i32 {
                                        k = 0;
                                        while k < 5 {
                                            if self.mem.u16(MAP_ROOM_DATA + j as u32 * 40 + 14 + ((k as u32) << 1))
                                                == self.map.map_current_room
                                            {
                                                self.mem[MAP_ROOM_DATA + j as u32 * 40 + 29] |= (1 << k) as u8;
                                                k = 5;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            }
                            SYS_CAMERARESET => {
                                // Makes the camera recenter on the players...
                                self.mem.set_f32(TARGET_XYZ, 0.0);
                                self.mem.set_f32(TARGET_XYZ + 4, 0.0);
                                self.mem.set_f32(TARGET_XYZ + 8, 5.0);
                                self.display_camera_position(1, 0.0, 0.0);
                            }
                            SYS_RESPAWNCHARACTER => {
                                // Respawns the given character, if it was reserved...
                                // m is the character index...
                                if m < MAX_CHARACTER as i32
                                    && m >= 0
                                    && self.object.main_character_reserve_on[m as usize] != 0
                                {
                                    self.object.main_character_on[m as usize] = 1;
                                }
                            }
                            SYS_RESERVECHARACTER => {
                                // Makes a character able to be respawned...
                                // m is the character index...
                                // j is TRUE to reserve the character, FALSE to unreserve it...
                                if m < MAX_CHARACTER as i32 && m >= 0 {
                                    self.object.main_character_reserve_on[m as usize] = j as u8;
                                }
                            }
                            SYS_SWAPCHARACTERS => {
                                // Switches one character's data with another, basically changing
                                // their slot numbers...  Used in the morph code to ensure that
                                // owners & targets stay the same when the new character is
                                // spawn'd...
                                // k and m are the character indices...
                                if k < MAX_CHARACTER as i32 && k >= 0 && m < MAX_CHARACTER as i32 && m >= 0 {
                                    // Swap the data...
                                    for j in 0..CHARACTER_SIZE {
                                        opcode = self.mem[character_ptr(k as u32) + j as u32];
                                        self.mem[character_ptr(k as u32) + j as u32] =
                                            self.mem[character_ptr(m as u32) + j as u32];
                                        self.mem[character_ptr(m as u32) + j as u32] = opcode;
                                    }

                                    // Now the script names...
                                    for j in 0..8i32 {
                                        opcode = self.mem[MAIN_CHARACTER_SCRIPT_NAME + k as u32 * 8 + j as u32];
                                        self.mem[MAIN_CHARACTER_SCRIPT_NAME + k as u32 * 8 + j as u32] =
                                            self.mem[MAIN_CHARACTER_SCRIPT_NAME + m as u32 * 8 + j as u32];
                                        self.mem[MAIN_CHARACTER_SCRIPT_NAME + m as u32 * 8 + j as u32] = opcode;
                                    }

                                    // And the script file pointers...
                                    call_address = self.object.main_character_script_start[k as usize];
                                    self.object.main_character_script_start[k as usize] =
                                        self.object.main_character_script_start[m as usize];
                                    self.object.main_character_script_start[m as usize] = call_address;

                                    // And the on/off switch...
                                    opcode = self.object.main_character_on[k as usize];
                                    self.object.main_character_on[k as usize] =
                                        self.object.main_character_on[m as usize];
                                    self.object.main_character_on[m as usize] = opcode;

                                    // And the reserve stuff...
                                    opcode = self.object.main_character_reserve_on[k as usize];
                                    self.object.main_character_reserve_on[k as usize] =
                                        self.object.main_character_reserve_on[m as usize];
                                    self.object.main_character_reserve_on[m as usize] = opcode;
                                }
                            }
                            SYS_LUCK => {
                                // Sets the global luck timer...
                                self.script.global_luck_timer = m as u16;
                            }
                            SYS_ROOMTEXTURE => {
                                // Sets one of the 32 textures being used by the currently running room...  Can change textures while running, but that'd be weird...
                                // k is the texture to set, m is a pointer to the RGB file thing...
                                // If j is TRUE it means we're doing textures for WROOMER...  DEVTOOL stuff...
                                k &= 31;
                                call_address = m as u32;
                                if call_address != NULL {
                                    call_address += 2;
                                    if j != 0 {
                                        if DEVTOOL {
                                            self.room.room_editor_texture[k as usize] = self.mem.u32(call_address);
                                        }
                                    } else {
                                        // Normal room texture fill in...
                                        arg_address = self.common.roombuffer
                                            + self.mem.u32(self.common.roombuffer + SRF_TEXTURE_OFFSET);
                                        arg_address += (k as u32) << 3;
                                        self.mem.set_u32(arg_address, self.mem.u32(call_address));
                                    }
                                }
                            }
                            SYS_DAMAGECHARACTER => {
                                // j is the index of the character to damage...
                                // k is (damage type<<16), (damage amount<<8), and (wound amount)
                                // m is the index of the character who's doing the damage...
                                self.damage.global_attacker = m as u16;
                                opcode = TEAM_NEUTRAL;
                                if m < MAX_CHARACTER as i32 && m >= 0 && self.object.main_character_on[m as usize] != 0
                                {
                                    opcode = self.mem[character_ptr(m as u32) + 78]; // The attacker's team;
                                    if m == j {
                                        // character is attacking itself...
                                        if opcode == TEAM_GOOD {
                                            opcode = TEAM_MONSTER;
                                        } else {
                                            opcode = TEAM_GOOD;
                                        }
                                    }
                                }
                                self.damage_character(
                                    j as u16,
                                    (k >> 16) as u8,
                                    (k >> 8) as u16 & 255,
                                    k as u16 & 255,
                                    opcode,
                                );
                            }
                            SYS_CAMERAZOOM => {
                                // m is the new zoom distance...
                                self.display.camera_to_distance = m as f32;
                                if self.display.camera_to_distance < MIN_CAMERA_DISTANCE {
                                    self.display.camera_to_distance = MIN_CAMERA_DISTANCE;
                                }
                                if self.display.camera_to_distance > MAX_CAMERA_DISTANCE {
                                    self.display.camera_to_distance = MAX_CAMERA_DISTANCE;
                                }
                            }
                            SYS_CAMERASPIN => {
                                // m is the new spin...
                                self.mem.set_u16(CAMERA_ROTATION_XY, m as u16);
                            }
                            SYS_ROOMRESTOCK => {
                                // Restocks a random object for the given room...
                                // m is the map room number
                                if m > -1
                                    && m < self.map.num_map_room as i32
                                    && self.mem[MAP_ROOM_DATA + m as u32 * 40 + 13] & MAP_ROOM_FLAG_BOSS == 0
                                {
                                    self.room_restock_monsters(
                                        self.model_slot_get_ptr(MAP_ROOM_DATA + m as u32 * 40),
                                        MAP_ROOM_DATA + m as u32 * 40 + 32,
                                        self.mem[MAP_ROOM_DATA + m as u32 * 40 + 30],
                                        self.mem[MAP_ROOM_DATA + m as u32 * 40 + 10] as u16,
                                        self.mem[MAP_ROOM_DATA + m as u32 * 40 + 10] as u16,
                                    );
                                }
                            }

                            ////Xuln's Saving System////
                            SYS_SAVE => {
                                // Saves the map and character data in the specified save slot
                                //  j is the slot number
                                self.script.slot = j;
                                self.mem.set_str(FILE, &format!("SAVE{}.DAT", self.script.slot));
                                fullpath = self.get_path_from_home(FILE);
                                if fullpath == NULL {
                                    fullpath = FILE;
                                }
                                self.script.savefile = self.fopen(fullpath, "wb");
                                self.script.savelog = self.fopen("SAVELOG.TXT", "w");
                                if self.script.savefile != NULL {
                                    self.files.write_str(self.script.savelog, "\n\n------------\n");
                                    self.files.write_str(self.script.savelog, "***SAVING***\n");
                                    self.files.write_str(self.script.savelog, "------------\n");
                                    self.files
                                        .write_str(self.script.savelog, &format!("SLOT: {}\n\n", self.script.slot));

                                    // Save number of rooms
                                    self.files.put(self.map.num_map_room as u8, self.script.savefile);
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("Num Map Room: {}\n", self.map.num_map_room),
                                    );

                                    // Save current room
                                    self.files.put(self.map.map_current_room as u8, self.script.savefile);
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("Current Room: {}\n\n", self.map.map_current_room),
                                    );
                                    self.script.size += 2;

                                    // Save Map
                                    for i in 0..self.map.num_map_room as i32 {
                                        self.files.write_str(self.script.savelog, &format!("Saving room {}:\n", i));
                                        self.script.file_index = self.sdf_find_index_by_data(
                                            self.model_slot_get_ptr(MAP_ROOM_DATA + i as u32 * 40),
                                        );
                                        if self.script.file_index != 65535 {
                                            self.files.write_str(
                                                self.script.savelog,
                                                &format!("   SRF FILE INDEX: {}\n", self.script.file_index),
                                            );
                                            self.script.file_name_type =
                                                self.sdf_get_filename(self.script.file_index, FILE_NAME);
                                            if self.script.file_index < self.datafile.sdf_num_files {
                                                self.files.write_str(
                                                    self.script.savelog,
                                                    &format!("   SRF FILE NAME: {}\n", self.mem.str(FILE_NAME)),
                                                );
                                                self.fwrite(FILE_NAME, 1, 8, self.script.savefile);
                                                self.script.size += 8;
                                            } else {
                                                self.files
                                                    .write_str(self.script.savelog, "   ERROR: Filename not found!\n");
                                                self.script.x = 0;
                                                while self.script.x < 8 {
                                                    self.files.put(0, self.script.savefile);
                                                    self.script.x += 1;
                                                }
                                            }
                                        } else {
                                            self.files.write_str(self.script.savelog, "   ERROR: Index not found!\n");
                                            self.script.x = 0;
                                            while self.script.x < 8 {
                                                self.files.put(0, self.script.savefile);
                                                self.script.x += 1;
                                            }
                                        }
                                        self.fwrite(MAP_ROOM_DATA + i as u32 * 40 + 4, 1, 36, self.script.savefile);
                                        self.files.write_str(
                                            self.script.savelog,
                                            &format!("   Wrote room {} to file\n\n", i),
                                        );
                                        self.script.size += 36;
                                    }

                                    // Save Characters
                                    self.files.write_str(self.script.savelog, "\nSaving Characters:\n");
                                    self.fwrite(
                                        LOCAL_PLAYER_CHARACTER,
                                        2,
                                        MAX_LOCAL_PLAYER as u32,
                                        self.script.savefile,
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("   Player 1 Index: {:3}\n", self.mem.u16(LOCAL_PLAYER_CHARACTER)),
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("   Player 2 Index: {:3}\n", self.mem.u16(LOCAL_PLAYER_CHARACTER + 2)),
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("   Player 3 Index: {:3}\n", self.mem.u16(LOCAL_PLAYER_CHARACTER + 4)),
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!(
                                            "   Player 4 Index: {:3}\n\n",
                                            self.mem.u16(LOCAL_PLAYER_CHARACTER + 6)
                                        ),
                                    );
                                    for i in 0..MAX_CHARACTER as i32 {
                                        self.fwrite(
                                            MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8,
                                            1,
                                            8,
                                            self.script.savefile,
                                        );
                                        self.files.put(self.object.main_character_on[i as usize], self.script.savefile);
                                        self.files.put(
                                            self.object.main_character_reserve_on[i as usize],
                                            self.script.savefile,
                                        );
                                        self.fwrite(character_ptr(i as u32), 1, 255, self.script.savefile);
                                        self.files.write_str(
                                            self.script.savelog,
                                            &format!(
                                                "   Character {:3}, Script Name: {:>8}, On: {}, Reserve: {}\n",
                                                i,
                                                self.mem.str(MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8),
                                                self.object.main_character_on[i as usize],
                                                self.object.main_character_reserve_on[i as usize]
                                            ),
                                        );
                                        self.script.size += 265;
                                    }

                                    // Save Particles
                                    self.files.write_str(self.script.savelog, "\nSaving Particles:\n");
                                    i = 0;
                                    while i < MAX_PARTICLE as i32 {
                                        if self.object.main_particle_script_start[i as usize] != NULL {
                                            self.obj_get_script_name(
                                                self.object.main_particle_script_start[i as usize],
                                                MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8,
                                            );
                                        }
                                        self.fwrite(
                                            MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8,
                                            1,
                                            8,
                                            self.script.savefile,
                                        );
                                        self.files.put(self.object.main_particle_on[i as usize], self.script.savefile);
                                        self.fwrite(
                                            particle_ptr(i as u32),
                                            1,
                                            PARTICLE_SIZE as u32,
                                            self.script.savefile,
                                        );

                                        // Convert file pointers to filenames
                                        k = 44;
                                        for j in 0..2i32 {
                                            if self.mem.u32(particle_ptr(i as u32) + k as u32) != 0 {
                                                self.script.file_index = self.sdf_find_index_by_data(
                                                    self.model_slot_get_ptr(particle_ptr(i as u32) + k as u32),
                                                );
                                                if self.script.file_index != 65535 {
                                                    self.script.file_name_type =
                                                        self.sdf_get_filename(self.script.file_index, FILE_NAME);
                                                    if self.script.file_index < self.datafile.sdf_num_files {
                                                        self.fwrite(FILE_NAME, 1, 8, self.script.savefile);
                                                        self.script.size += 8;
                                                    } else {
                                                        self.script.x = 0;
                                                        while self.script.x < 8 {
                                                            self.files.put(0, self.script.savefile);
                                                            self.script.x += 1;
                                                        }
                                                        // Clear string
                                                        self.script.str_length = self.mem.strlen(FILE_NAME);
                                                        self.script.x = 0;
                                                        while self.script.x < self.script.str_length {
                                                            self.mem[FILE_NAME + self.script.x as u32] = 0;
                                                            self.script.x += 1;
                                                        }
                                                    }
                                                } else {
                                                    self.script.x = 0;
                                                    while self.script.x < 8 {
                                                        self.files.put(0, self.script.savefile);
                                                        self.script.x += 1;
                                                    }
                                                    // Clear string
                                                    self.script.str_length = self.mem.strlen(FILE_NAME);
                                                    self.script.x = 0;
                                                    while self.script.x < self.script.str_length {
                                                        self.mem[FILE_NAME + self.script.x as u32] = 0;
                                                        self.script.x += 1;
                                                    }
                                                }
                                            } else {
                                                self.script.x = 0;
                                                while self.script.x < 8 {
                                                    self.files.put(0, self.script.savefile);
                                                    self.script.x += 1;
                                                }
                                                // Clear string
                                                self.script.str_length = self.mem.strlen(FILE_NAME);
                                                self.script.x = 0;
                                                while self.script.x < self.script.str_length {
                                                    self.mem[FILE_NAME + self.script.x as u32] = 0;
                                                    self.script.x += 1;
                                                }
                                            }
                                            if j == 0 {
                                                self.mem.strcpy(FILE_NAME2, FILE_NAME);
                                            }
                                            k += 24;
                                        }

                                        self.files.write_str(self.script.savelog, &format!("   Particle {:4}, Script Name: {:>8}, On: {}, Image1: {:>8}, Image2: {:>8}\n", i, self.mem.str(MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8), self.object.main_particle_on[i as usize], self.mem.str(FILE_NAME2), self.mem.str(FILE_NAME)));
                                        self.script.size += 88 + 9;
                                        i += 1;
                                    }

                                    // Save Extra Stuff
                                    self.fwrite(CAMERA_ROTATION_XY, 2, 1, self.script.savefile);
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("\nCamera Spin: {}\n", self.mem.u16(CAMERA_ROTATION_XY)),
                                    );

                                    // The End
                                    self.files.close(self.script.savefile);
                                    self.files.close(self.script.savelog);
                                    log!("INFO:   Saving game to Slot {}...", self.script.slot);
                                    log!("INFO:   Wrote {} bytes to SAVE{}.DAT", self.script.size, self.script.slot);
                                } else {
                                    log!("ERROR:  Couldn't open SAVE{}.DAT", self.script.slot);
                                }
                            }

                            SYS_LOAD => {
                                // Loads the map and character data in the specified save slot
                                //  j is the slot number
                                self.script.slot = j;
                                self.mem.set_str(FILE, &format!("SAVE{}.DAT", self.script.slot));
                                fullpath = self.get_path_from_home(FILE);
                                if fullpath == NULL {
                                    fullpath = FILE;
                                }
                                self.script.loadfile = self.fopen(fullpath, "rb");
                                self.script.savelog = self.fopen("SAVELOG.TXT", "w");
                                if self.script.loadfile != NULL {
                                    self.files.write_str(self.script.savelog, "\n\n------------\n");
                                    self.files.write_str(self.script.savelog, "***LOADING***\n");
                                    self.files.write_str(self.script.savelog, "------------\n");
                                    self.files
                                        .write_str(self.script.savelog, &format!("SLOT: {}\n\n", self.script.slot));

                                    // Load Number of Rooms
                                    self.map.num_map_room = self.files.get(self.script.loadfile) as u16;
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("Num Map Room: {}\n", self.map.num_map_room),
                                    );

                                    // Load Current Room
                                    self.map.map_current_room = self.files.get(self.script.loadfile) as u16;
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("Current Room: {}\n\n", self.map.map_current_room),
                                    );

                                    // Load Map
                                    for i in 0..self.map.num_map_room as i32 {
                                        self.files.write_str(self.script.savelog, &format!("Loading room {}:\n", i));

                                        // Clear string
                                        self.script.str_length = self.mem.strlen(FILE_NAME);
                                        self.script.x = 0;
                                        while self.script.x < self.script.str_length {
                                            self.mem[FILE_NAME + self.script.x as u32] = 0;
                                            self.script.x += 1;
                                        }

                                        // Read SRF filename
                                        self.fread(FILE_NAME, 1, 8, self.script.loadfile);
                                        if self.mem[FILE_NAME] != 0 {
                                            self.mem.strcat(FILE_NAME, ".SRF");
                                            self.files.write_str(
                                                self.script.savelog,
                                                &format!("   SRF FILE NAME: {}\n", self.mem.str(FILE_NAME)),
                                            );
                                            {
                                                let srf_index = self.sdf_find_index(FILE_NAME);
                                                self.model_slot_set_ptr(
                                                    MAP_ROOM_DATA + i as u32 * 40,
                                                    if srf_index != NULL {
                                                        self.sdf_index_get_data(srf_index)
                                                    } else {
                                                        NULL
                                                    },
                                                );
                                            }
                                            self.script.file_index = self.sdf_find_index_by_data(
                                                self.model_slot_get_ptr(MAP_ROOM_DATA + i as u32 * 40),
                                            );
                                            if self.script.file_index != 65535 {
                                                self.files.write_str(
                                                    self.script.savelog,
                                                    &format!("   SRF FILE INDEX: {}\n", self.script.file_index),
                                                );
                                            } else {
                                                self.files.write_str(
                                                    self.script.savelog,
                                                    "   No index found for the specified filename.\n",
                                                );
                                            }
                                        }
                                        self.fread(MAP_ROOM_DATA + i as u32 * 40 + 4, 1, 36, self.script.loadfile);
                                    }

                                    // Load Characters
                                    self.files.write_str(self.script.savelog, "\nLoading Characters:\n");
                                    self.fread(
                                        LOCAL_PLAYER_CHARACTER,
                                        2,
                                        MAX_LOCAL_PLAYER as u32,
                                        self.script.loadfile,
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("   Player 1 Index: {:3}\n", self.mem.u16(LOCAL_PLAYER_CHARACTER)),
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("   Player 2 Index: {:3}\n", self.mem.u16(LOCAL_PLAYER_CHARACTER + 2)),
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("   Player 3 Index: {:3}\n", self.mem.u16(LOCAL_PLAYER_CHARACTER + 4)),
                                    );
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!(
                                            "   Player 4 Index: {:3}\n\n",
                                            self.mem.u16(LOCAL_PLAYER_CHARACTER + 6)
                                        ),
                                    );
                                    for i in 0..MAX_CHARACTER as i32 {
                                        self.fread(
                                            MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8,
                                            1,
                                            8,
                                            self.script.loadfile,
                                        );
                                        self.object.main_character_on[i as usize] =
                                            self.files.get(self.script.loadfile) as u8;
                                        self.object.main_character_reserve_on[i as usize] =
                                            self.files.get(self.script.loadfile) as u8;
                                        self.fread(character_ptr(i as u32), 1, 255, self.script.loadfile);
                                        self.files.write_str(
                                            self.script.savelog,
                                            &format!(
                                                "   Character {}, Script Name: {}, On: {}, Reserve: {}\n",
                                                i,
                                                self.mem.str(MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8),
                                                self.object.main_character_on[i as usize],
                                                self.object.main_character_reserve_on[i as usize]
                                            ),
                                        );

                                        // Find the script start file pointer
                                        index = self.sdf_find_filetype(
                                            MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8,
                                            SDF_FILE_IS_RUN,
                                        );
                                        if index != NULL {
                                            self.object.main_character_script_start[i as usize] =
                                                self.sdf_index_get_data(index);

                                            // Clear out model assigns...
                                            self.script.x = 256;
                                            while self.script.x < 616 {
                                                self.mem.fill(character_ptr(i as u32) + self.script.x as u32, 0, 24);
                                                self.script.x += 24;
                                            }

                                            // Setup Model
                                            call_address = self.script.current_object_data;
                                            self.script.script_temp_i = self.script.current_object_item as i32;
                                            self.script.looking_for_fast_function = true;
                                            self.fast_run_script(
                                                self.object.main_character_script_start[i as usize],
                                                FAST_FUNCTION_MODELSETUP,
                                                character_ptr(i as u32),
                                            );
                                            self.script.current_object_data = call_address;
                                            self.script.current_object_item = self.script.script_temp_i as u16;
                                        }
                                    }

                                    // Load Particles
                                    self.files.write_str(self.script.savelog, "\nLoading Particles:\n");
                                    i = 0;
                                    while i < MAX_PARTICLE as i32 {
                                        self.fread(
                                            MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8,
                                            1,
                                            8,
                                            self.script.loadfile,
                                        );
                                        self.object.main_particle_on[i as usize] =
                                            self.files.get(self.script.loadfile) as u8;
                                        self.fread(
                                            particle_ptr(i as u32),
                                            1,
                                            PARTICLE_SIZE as u32,
                                            self.script.loadfile,
                                        );

                                        // Clear strings
                                        self.script.str_length = self.mem.strlen(FILE_NAME);
                                        self.script.x = 0;
                                        while self.script.x < self.script.str_length {
                                            self.mem[FILE_NAME + self.script.x as u32] = 0;
                                            self.script.x += 1;
                                        }
                                        self.script.str_length = self.mem.strlen(FILE_NAME2);
                                        self.script.x = 0;
                                        while self.script.x < self.script.str_length {
                                            self.mem[FILE_NAME2 + self.script.x as u32] = 0;
                                            self.script.x += 1;
                                        }

                                        // Load image1
                                        self.fread(FILE_NAME, 1, 8, self.script.loadfile);
                                        if self.mem[FILE_NAME] != 0 {
                                            index = self.sdf_find_filetype(FILE_NAME, SDF_FILE_IS_RGB);
                                            if index != NULL {
                                                self.model_slot_set_ptr(
                                                    particle_ptr(i as u32) + 44,
                                                    self.sdf_index_get_data(index),
                                                );
                                            }
                                        }

                                        // Load image2
                                        self.fread(FILE_NAME2, 1, 8, self.script.loadfile);
                                        if self.mem[FILE_NAME2] != 0 {
                                            index = self.sdf_find_filetype(FILE_NAME2, SDF_FILE_IS_RGB);
                                            if index != NULL {
                                                self.model_slot_set_ptr(
                                                    particle_ptr(i as u32) + 68,
                                                    self.sdf_index_get_data(index),
                                                );
                                            }
                                        }

                                        self.files.write_str(self.script.savelog, &format!("   Particle {:4}, Script Name: {:>8}, On: {}, Image1: {:>8}, Image2: {:>8}\n", i, self.mem.str(MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8), self.object.main_particle_on[i as usize], self.mem.str(FILE_NAME), self.mem.str(FILE_NAME2)));

                                        // Find the script start file pointer
                                        index = self.sdf_find_filetype(
                                            MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8,
                                            SDF_FILE_IS_RUN,
                                        );
                                        if index != NULL {
                                            self.object.main_particle_script_start[i as usize] =
                                                self.sdf_index_get_data(index);
                                        }
                                        i += 1;
                                    }

                                    // Load Extra Stuff
                                    self.fread(CAMERA_ROTATION_XY, 2, 1, self.script.loadfile);
                                    self.files.write_str(
                                        self.script.savelog,
                                        &format!("   Camera Spin: {}\n", self.mem.u16(CAMERA_ROTATION_XY) as i16),
                                    );

                                    // Finish Up
                                    self.files.close(self.script.loadfile);
                                    self.files.close(self.script.savelog);
                                    log!("INFO:   Loading game from Slot {}", self.script.slot);
                                } else {
                                    log!("ERROR:  Couldn't open SAVE{}.DAT", self.script.slot);
                                }
                            }
                            ////End of Xuln's Saving System////
                            SYS_MODELCHECKHACK if DEVTOOL => {
                                log!("INFO:   Model Check Hack...");
                                j = 256;
                                i = 0;
                                while i < 15 {
                                    k = self.model_slot_get_ptr(self.script.current_object_data + j as u32) as i32;
                                    if self.sdf_find_index_by_data(k as u32) == 65535 {
                                        log!(
                                            "ERROR:    No match found for RDY slot {} ({:x} == {})",
                                            i,
                                            self.script.current_object_data + j as u32,
                                            k
                                        );
                                    }
                                    j += 24;
                                    i += 1;
                                }
                            }
                            _ => {}
                        }
                        int_stack.push(opcode as i32);
                    }
                    OPCODE_SYSTEMGET => {
                        // Returns a requested value
                        let mut k = int_stack.pop(); // SubNumber...  like Button 5
                        let mut j = int_stack.pop(); // Number...  like Cursor 2
                        i = int_stack.pop(); // Type...
                        match i {
                            SYS_INVALID => {
                                i = 1;
                            }
                            SYS_PLAYERDEVICE => {
                                // k is the local player number, j is the request type (DEVICE_NUMBER, DEVICE_LEFT_BUTTON, etc.)
                                j &= MAX_LOCAL_PLAYER - 1;
                                if k == PLAYER_DEVICE_TYPE {
                                    // Current device...
                                    i = self.input.player_device_type[j as usize] as i32;
                                } else {
                                    // Current button bindings...
                                    if (0..MAX_PLAYER_DEVICE_BUTTON).contains(&k) {
                                        i = self.input.player_device_button[j as usize][k as usize] as i32;
                                    }
                                }
                            }
                            SYS_NUMJOYSTICK => {
                                i = self.input.num_joystick;
                            }
                            SYS_WINDOWSCALE => {
                                i = ((self.script.script_window_scale - 6.0) * 600.0) as i32;
                            }
                            SYS_KEYPRESSED => {
                                i = 0;
                                if j < MAX_KEY as i32 && self.input.input_active == 0 {
                                    i = self.input.window_key_pressed[j as usize] as i32;
                                }
                            }
                            SYS_KEYDOWN => {
                                i = 0;
                                if j < MAX_KEY as i32 && self.input.input_active == 0 {
                                    i = self.input.key_down[j as usize] as i32;
                                }
                            }
                            SYS_TOPWINDOW => {
                                i = self.object.main_used_window_count as i32;
                                if i > 0 {
                                    i = self.object.main_window_order[self.object.main_used_window_count as usize - 1]
                                        as i32;
                                    i = (window_ptr(i as u32) == self.script.current_object_data) as i32;
                                }
                            }
                            SYS_SFXVOLUME => {
                                i = self.sound.master_sfx_volume as i32;
                            }
                            SYS_MUSICVOLUME => {
                                i = self.sound.master_music_volume as i32;
                            }
                            SYS_MESSAGE => {
                                i = (MESSAGE_BUFFER
                                    + ((self.message.message_read as u32 - j as u32) & (MESSAGE_MAX as u32 - 1)) * 128)
                                    as i32;
                            }
                            SYS_USERLANGUAGE => {
                                i = self.engine.user_language as i32;
                            }
                            SYS_FILENAME => {
                                if j < self.datafile.sdf_num_files {
                                    index = self.datafile.sdf_index + ((j as u32) << 4);
                                    opcode = self.mem[index + 4] & 15;
                                    if opcode != SDF_FILE_IS_UNUSED {
                                        i = 0;
                                        while i < 8
                                            && self.mem[self.datafile.sdf_index + (((j as u32) << 4) + 8 + i as u32)]
                                                != 0
                                        {
                                            self.mem[SYSTEM_FILE_NAME + i as u32] =
                                                self.mem[self.datafile.sdf_index + (((j as u32) << 4) + 8 + i as u32)];
                                            i += 1;
                                        }
                                        self.mem[SYSTEM_FILE_NAME + i as u32] = b'.';
                                        i += 1;
                                        for k in 0..4i32 {
                                            self.mem[SYSTEM_FILE_NAME + i as u32] =
                                                self.mem[SDF_EXTENSION + opcode as u32 * 4 + k as u32];
                                            i += 1;
                                        }
                                        i = SYSTEM_FILE_NAME as i32;
                                    } else {
                                        i = UNUSED_FILE_NAME as i32;
                                    }
                                } else {
                                    self.mem[SYSTEM_FILE_NAME] = 0;
                                    i = SYSTEM_FILE_NAME as i32;
                                }
                            }
                            SYS_FILESIZE => {
                                if j < self.datafile.sdf_num_files {
                                    index = self.datafile.sdf_index + ((j as u32) << 4);
                                    opcode = self.mem[index + 4] & 15;
                                    if opcode != SDF_FILE_IS_UNUSED {
                                        k = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;
                                        self.mem.set_str(SYSTEM_FILE_NAME, &format!("{:8}", k));
                                        i = SYSTEM_FILE_NAME as i32;
                                    } else {
                                        self.mem.set_str(SYSTEM_FILE_NAME, &format!("{:8}", 0));
                                        i = SYSTEM_FILE_NAME as i32;
                                    }
                                } else {
                                    self.mem[SYSTEM_FILE_NAME] = 0;
                                    i = SYSTEM_FILE_NAME as i32;
                                }
                            }
                            SYS_FILEFTPFLAG => {
                                i = 0;
                                if j < self.datafile.sdf_num_files {
                                    opcode = self.mem[index + 4];
                                    if opcode & 15 != SDF_FILE_IS_UNUSED {
                                        i = (opcode & SDF_FLAG_NO_UPDATE == SDF_FLAG_NO_UPDATE) as i32;
                                    }
                                }
                            }
                            SYS_FILECOUNT => {
                                i = self.datafile.sdf_num_files;
                            }
                            SYS_FILEFREE => {
                                i = self.datafile.sdf_extra_files;
                            }
                            SYS_DEVTOOL => {
                                if DEVTOOL {
                                    i = 1;
                                } else {
                                    i = 0;
                                }
                            }
                            SYS_CURSORPOS => {
                                if k == X as i32 {
                                    e = self.input.mouse_x - self.script.script_window_x;
                                } else {
                                    e = self.input.mouse_y - self.script.script_window_y;
                                }
                                if self.script.script_window_scale > 0.0 {
                                    i = (e * 100.0 / self.script.script_window_scale) as i32;
                                } else {
                                    i = 0;
                                }
                            }
                            SYS_CURSORBUTTONDOWN => {
                                k &= MAX_MOUSE_BUTTON - 1;
                                i = self.input.mouse_down[k as usize] as i32;
                            }
                            SYS_MODELSELECT => {
                                i = self.render.select_num as i32;
                            }
                            SYS_MODELTEXFLAGSALPHA => {
                                call_address = self.get_start_of_triangles(j as u32, k as u16, (k >> 16) as u8);
                                i = 0;
                                if call_address != NULL && self.mem[call_address] != 0 {
                                    call_address += 1;
                                    i = self.mem[call_address] as i32; // Flags
                                    i <<= 8;
                                    call_address += 1;
                                    i += self.mem[call_address] as i32; // Alpha
                                }
                            }
                            SYS_MODELMAXFRAME => {
                                i = self.mem.u16(j as u32 + 4) as i32;
                            }
                            SYS_MODELFRAMEFLAGS => {
                                call_address = self.get_start_of_frame(j as u32, k as u16);
                                i = 0;
                                if call_address != NULL {
                                    i = self.mem[call_address + 1] as i32;
                                }
                            }
                            SYS_MODELFRAMEACTIONNAME => {
                                call_address = self.get_start_of_frame(j as u32, k as u16);
                                i = 0;
                                if call_address != NULL {
                                    i = self.mem[call_address] as i32;
                                }
                            }
                            SYS_MODELACTIONSTART => {
                                k &= 255;
                                i = 65535;
                                if k < ACTION_MAX as i32 {
                                    call_address = j as u32;
                                    if call_address == NULL {
                                        call_address = self.model_slot_get_ptr(self.script.current_object_data + 256);
                                    }
                                    call_address += 6;
                                    i = self.mem.u16(call_address + k as u32 * 2) as i32;
                                }
                            }
                            SYS_MODELFRAMEBASEMODEL => {
                                i = self.render_change_frame_base_model(j as u32, k as u16, 65535) as i32;
                            }
                            SYS_MODELFRAMEOFFSETX => {
                                call_address = self.get_start_of_frame(j as u32, k as u16);
                                i = 0;
                                if call_address != NULL {
                                    i = (self.mem.f32(call_address + 3) * 256.0) as i32;
                                }
                            }
                            SYS_MODELFRAMEOFFSETY => {
                                call_address = self.get_start_of_frame(j as u32, k as u16);
                                i = 0;
                                if call_address != NULL {
                                    i = (self.mem.f32(call_address + 7) * 256.0) as i32;
                                }
                            }
                            SYS_MODELEXTERNALFILENAME => {
                                i = self.render_get_set_external_linkage(j as u32, NULL) as i32;
                            }
                            SYS_MODELSHADOWTEXTURE => {
                                call_address = j as u32;
                                call_address += 6 + (ACTION_MAX << 1) + (k as u32 & 3);
                                i = self.mem[call_address] as i32;
                            }
                            SYS_MODELSHADOWALPHA => {
                                call_address = self.get_start_of_frame_shadows(j as u32, k as u16);
                                i = 0;
                                if call_address != NULL {
                                    for j in 0..4i32 {
                                        if self.mem[call_address] != 0 {
                                            i |= ((self.mem[call_address] >> 4) as i32) << (j << 2);
                                            call_address += 33;
                                        } else {
                                            call_address += 1;
                                        }
                                    }
                                }
                            }
                            SYS_MODELNUMTRIANGLE => {
                                i = 0;
                                for m in 0..4i32 {
                                    call_address = self.get_start_of_triangles(j as u32, k as u16, m as u8);
                                    if call_address != NULL && self.mem[call_address] != 0 {
                                        call_address += 3;
                                        i += self.mem.u16(call_address) as i32;
                                    }
                                }
                            }
                            SYS_MODELNUMCARTOONLINE => {
                                i = 0;
                                call_address = self.get_start_of_triangles(j as u32, k as u16, 4);
                                if call_address != NULL {
                                    i = self.mem.u16(call_address) as i32;
                                }
                            }
                            SYS_MODELSARELINKABLE => {
                                i = (self.get_number_of_bones(j as u32) == self.get_number_of_bones(k as u32)) as i32;
                            }
                            SYS_LASTKEYPRESSED => {
                                if j == 1 {
                                    i = self.input.last_key_pressed as i32;
                                } else if j > 1 {
                                    i = self.input.last_btn_pressed as i32;
                                }
                                self.input.last_btn_pressed = 0;
                                self.input.last_key_pressed = 0;
                            }
                            SYS_CURSORLASTPOS => {
                                if k == X as i32 {
                                    e = self.input.mouse_last_x - self.script.script_window_x;
                                } else {
                                    e = self.input.mouse_last_y - self.script.script_window_y;
                                }
                                if self.script.script_window_scale > 0.0 {
                                    i = (e * 100.0 / self.script.script_window_scale) as i32;
                                } else {
                                    i = 0;
                                }
                            }
                            SYS_CURSORINOBJECT => {
                                i = (self.input.mouse_last_object == self.script.current_object_data) as i32;
                            }
                            SYS_NUMKANJI => {
                                i = 0;
                                if self.display.kanji_data != NULL {
                                    i = self.mem[self.display.kanji_data] as i32;
                                    i <<= 8;
                                    i += self.mem[self.display.kanji_data + 1] as i32;
                                }
                            }
                            SYS_NUMKANJITRIANGLE => {
                                i = 0;
                                if self.display.kanji_data != NULL {
                                    i = self.sdf_read_unsigned_short(self.display.kanji_data) as i32;
                                    if j < i {
                                        call_address = self.display.kanji_data + 2 + ((j as u32) << 2);
                                        j = self.sdf_read_unsigned_int(call_address) as i32;
                                        call_address = self.display.kanji_data + j as u32;
                                        j = self.mem[call_address] as i32;
                                        call_address += 1;
                                        call_address += (j as u32) << 1;
                                        i = self.mem[call_address] as i32;
                                    } else {
                                        i = 0;
                                    }
                                }
                            }
                            SYS_CURSORSCREENPOS => {
                                if k == X as i32 {
                                    i = self.input.mouse_x as i32;
                                } else {
                                    i = self.input.mouse_y as i32;
                                }
                            }
                            SYS_DAMAGEAMOUNT => {
                                i = self.damage.global_damage_amount as i32;
                            }
                            SYS_COLLISIONCHAR => {
                                i = self.render.global_bump_char as i32;
                            }
                            SYS_MAINVIDEOFRAME => {
                                i = self.engine.main_video_frame as i32;
                            }
                            SYS_MAINGAMEFRAME => {
                                i = self.engine.main_game_frame as i32;
                            }
                            SYS_MAINFRAMESKIP => {
                                i = self.engine.main_frame_skip as i32;
                            }
                            SYS_FINDDATASIZE => {
                                // k is the start of a file's data...
                                call_address = k as u32;
                                arg_address = self.datafile.sdf_index;
                                i = 0;
                                j = 0;
                                while j < self.datafile.sdf_num_files {
                                    if self.mem[arg_address + 4] & 15 != SDF_FILE_IS_UNUSED
                                        && call_address == self.sdf_index_get_data(arg_address)
                                    {
                                        j = self.datafile.sdf_num_files;
                                        i = self.sdf_read_unsigned_int(arg_address + 4) as i32 & 0x00FFFFFF;
                                    }
                                    arg_address += 16;
                                    j += 1;
                                }
                            }
                            SYS_ARCTANANGLE => {
                                // Return the arctangent angle of the given x, y coordinates
                                // !!!BAD!!!
                                // !!!BAD!!!  Better way of doin' this...
                                // !!!BAD!!!
                                i = ((atan2(-j as f32, k as f32) + PI) * (180.0 / PI)) as i32;
                            }
                            SYS_MAINSERVERLOCATED => {
                                // !!!BAD!!!
                                // !!!BAD!!! Stupid...
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_SHARDLIST => {
                                // j is continent, k is direction
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid...
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_SHARDLISTPING => {
                                // k is the letter...
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid...
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_SHARDLISTPLAYERS => {
                                // k is the letter...
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid...
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_VERSIONERROR => {
                                // k is the subrequest...
                                //   0 is do we have an error?
                                //   1 is what executable version is required?
                                //   2 is what data version is required?
                                i = self.network.global_version_error as i32;
                                if k == 1 {
                                    i = self.network.required_executable_version as i32;
                                }
                                if k == 2 {
                                    i = self.network.required_data_version as i32;
                                }
                            }
                            SYS_STARTGAME => {
                                i = self.engine.play_game_active as i32;
                            }
                            SYS_NETWORKON => {
                                i = self.network.network_on as i32;
                            }
                            SYS_MAINGAMEACTIVE => {
                                i = self.engine.main_game_active as i32;
                            }
                            SYS_NETWORKGAMEACTIVE => {
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_TRYINGTOJOINGAME => {
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_JOINPROGRESS => {
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_GAMESEED => {
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid...  Change to map_seed...
                                // !!!BAD!!!
                                i = self.random.game_seed as i32;
                            }
                            SYS_LOCALPASSWORDCODE => {
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid...
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_NUMNETWORKPLAYER => {
                                i = self.network.num_remote as i32;
                            }
                            SYS_NETWORKFINISHED => {
                                // Only returns TRUE if all the network handling is done...
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid...
                                // !!!BAD!!!
                                i = 1;
                            }
                            SYS_SERVERSTATISTICS => {
                                // !!!BAD!!!
                                // !!!BAD!!!  Stupid...
                                // !!!BAD!!!
                                i = 0;
                            }
                            SYS_LOCALPLAYER => {
                                // j is the local player (0-3)...  Return value needn't be a valid character...
                                j &= MAX_LOCAL_PLAYER - 1;
                                i = self.mem.u16(LOCAL_PLAYER_CHARACTER + j as u32 * 2) as i32;
                            }
                            SYS_FPS => {
                                // Return the Frames per second...
                                i = self.common.main_timer_fps as i32;
                            }
                            SYS_RANDOMSEED => {
                                // Return the random seed...
                                i = self.random.next_random as i32;
                            }
                            SYS_GLOBALATTACKSPIN => {
                                // Return the global attack spin...
                                i = self.damage.global_attack_spin as i32;
                            }
                            SYS_GLOBALATTACKER => {
                                // Return whoever did damage...
                                i = self.damage.global_attacker as i32;
                            }
                            SYS_DEBUGACTIVE => {
                                if DEVTOOL {
                                    i = self.engine.debug_active as i32;
                                } else {
                                    i = 0;
                                }
                            }
                            SYS_DAMAGECOLOR => {
                                // Returns the color of a specific damage type (for the little numbers that pop up)...
                                // k is the damage type...
                                k %= MAX_DAMAGE_TYPE;
                                i = ((self.damage.damage_color_rgb[k as usize][0] as i32) << 16)
                                    + ((self.damage.damage_color_rgb[k as usize][1] as i32) << 8)
                                    + self.damage.damage_color_rgb[k as usize][2] as i32;
                            }
                            SYS_ITEMREGISTRYSCRIPT => {
                                // Returns an item's script...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_script[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYICON => {
                                // Returns an item's icon image...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_icon[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYOVERLAY => {
                                // Returns an item's overlay image...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_overlay[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYPRICE => {
                                // Returns an item's shop price...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_price[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYFLAGS => {
                                // Returns an item's flags...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_flags[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYSTR => {
                                // Returns an item's minimum strength requirement...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_str[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYDEX => {
                                // Returns an item's minimum dexterity requirement...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_dex[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYINT => {
                                // Returns an item's minimum intelligence requirement...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_int[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYMANA => {
                                // Returns an item's minimum manamax requirement...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_mana[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYAMMO => {
                                // Returns an item's ammo number (to be displayed over the item's icon)...
                                // j is the item type index number...
                                j %= MAX_ITEM_TYPE;
                                i = self.item.item_type_ammo[j as usize] as i32;
                            }
                            SYS_ITEMREGISTRYNAME => {
                                // Runs the GetName() function for the given item type...
                                // j is the item type index number...
                                self.item.global_item_index = j as u16;
                                i = self.item_get_type_name(j as u16) as i32;
                            }
                            SYS_WEAPONGRIP => {
                                // Gets the grip (left or right) for the weapon setup call...
                                i = self.item.weapon_setup_grip as i32;
                            }
                            SYS_DEFENSERATING => {
                                // Returns the accumulated amount for a given damage type...
                                // k is the damage type
                                i = self.damage.global_defense_rating[(k % MAX_DAMAGE_TYPE) as usize] as i32;
                            }
                            SYS_CURSORBUTTONPRESSED => {
                                // Returns the cursor button pressed state for a given button
                                // k is the button...
                                k &= MAX_MOUSE_BUTTON - 1;
                                i = self.input.mouse_pressed[k as usize] as i32;
                            }
                            SYS_MEMBUFFER => {
                                // Returns a pointer to the given buffer...
                                // k is the buffer number...
                                if k < 2 {
                                    i = self.common.mainbuffer as i32;
                                }
                                if k == 2 {
                                    i = self.common.subbuffer as i32;
                                }
                                if k == 3 {
                                    i = self.common.thirdbuffer as i32;
                                }
                                if k == 4 {
                                    i = self.common.fourthbuffer as i32;
                                }
                                if k > 4 {
                                    // !!!BAD!!!
                                    // !!!BAD!!!
                                    // !!!BAD!!!
                                    log!("ERROR:  Membuffer MAPBUFFER requested...");
                                    i = 0_i32;
                                    // !!!BAD!!!
                                    // !!!BAD!!!
                                    // !!!BAD!!!
                                }
                            }
                            SYS_ROOMSELECT => {
                                i = self.room.room_select_num as i32;
                            }
                            SYS_ROOMEXTERIORWALLFLAGS => {
                                // j is pointer to srf data...
                                i = 0;
                                if self.room.room_select_num > 1 {
                                    i = self.room.room_select_list[self.room.room_select_num as usize - 2] as i32;
                                    k = self.room.room_select_list[self.room.room_select_num as usize - 1] as i32;
                                    i = self.room_srf_exterior_wall_flags(j as u32, i as u16, k as u16, false, 0)
                                        as i32;
                                }
                            }
                            SYS_ROOMGROUP => {
                                i = self.room.global_room_active_group as i32;
                            }
                            SYS_ROOMOBJECT => {
                                if k == 0 {
                                    i = self.room.global_room_active_object as i32;
                                } else {
                                    i = self.room.global_room_active_object_data as i32;
                                }
                            }
                            SYS_ROOMTEXTUREFLAGS => {
                                // j is the srf file, k is the texture (0-31)...
                                i = self.room_srf_textureflags(j as u32, k as u8, false, 0) as i32;
                            }
                            SYS_MOUSELASTOBJECT => {
                                i = self.input.mouse_last_object as i32;
                            }
                            SYS_MOUSELASTITEM => {
                                i = self.input.mouse_last_item as i32;
                            }
                            SYS_MOUSELASTSCRIPT => {
                                i = 0;
                                if self.input.mouse_last_object >= window_ptr(0)
                                    && self.input.mouse_last_object <= window_ptr(MAX_WINDOW - 1)
                                {
                                    i = (self.input.mouse_last_object - window_ptr(0)) as i32 / WINDOW_SIZE;
                                    i = self.object.main_window_script_start[i as usize] as i32;
                                }
                            }
                            SYS_ITEMINDEX => {
                                // Returns the index of the item that the current script is for...
                                // Used to figure out if weapons & armor are enchanted variants of main type...
                                i = self.item.global_item_index as i32;
                            }
                            SYS_WEAPONREFRESHXYZ => {
                                // Returns one of the XYZ coordinates we generated earlier...
                                // Should only be called during a weapon item's Refresh() function,
                                // and only after a set call to SYS_WEAPONREFRESHXYZ...
                                // k is the axis...
                                // Return value is scaled by 1000...
                                i = 0;
                                if k >= X as i32 && k <= Z as i32 {
                                    i = (self.item.weapon_refresh_xyz[k as usize] * 1000.0) as i32;
                                }
                            }
                            SYS_WEAPONREFRESHBONENAME => {
                                // Returns the bone name used by the weapon refresh functions...  So you can tell
                                // which weapon slot you're dealing with...
                                i = self.item.global_item_bone_name as i32;
                            }
                            SYS_KEEPITEM => {
                                // Returns the value of the global variable...
                                i = self.script.global_keep_item;
                            }
                            SYS_FREEPARTICLE => {
                                // Returns number of unused particles...
                                i = self.object.main_unused_particle_count as i32;
                            }
                            SYS_ROOMWATERLEVEL => {
                                // Returns the room_water_level...  Multiplied by 100 to fit to int...
                                i = (self.room.room_water_level * 100.0) as i32;
                            }
                            SYS_ROOMWATERTYPE => {
                                // Returns the room_water_type...
                                i = self.room.room_water_type as i32;
                            }
                            SYS_MAPSIDENORMAL => {
                                // Returns the vector components that tell which way the camera is facing...  Multiplied by 100 to fit to int...
                                // j is the axis...
                                i = (self.display.map_side_xy[(j & 1) as usize] * 100.0) as i32;
                            }
                            SYS_MESSAGESIZE => {
                                // Returns the number of characters across that should be printed in the message window...
                                i = self.message.message_size as i32;
                            }
                            SYS_FASTFUNCTIONFOUND => {
                                // Returns TRUE if the last SYS_FASTFUNCTION or SYS_CHARFASTFUNCTION found a corresponding script function to run...
                                i = self.script.fast_function_found as i32;
                            }
                            SYS_INPUTACTIVE => {
                                // Returns the current input active timer...
                                i = self.input.input_active as i32;
                            }
                            SYS_LOCALPLAYERINPUT => {
                                // Used by WSTATUS window to read player inputs for inventory control via joystick/keyboard...
                                // j is the local player number (0-3), k is the input button to read...
                                j &= MAX_LOCAL_PLAYER - 1;
                                i = 0;
                                if k >= 0 {
                                    if k < 4 {
                                        i = self.input.player_device_button_pressed_copy[j as usize][k as usize] as i32;
                                    } else {
                                        if k == PLAYER_DEVICE_BUTTON_ITEMS as i32 {
                                            i = self.input.player_device_inventory_toggle[j as usize] as i32;
                                        }
                                        if k == PLAYER_DEVICE_BUTTON_MOVE_UP as i32
                                            || k == PLAYER_DEVICE_BUTTON_MOVE_DOWN as i32
                                        {
                                            i = (self.input.player_device_xy[j as usize][Y] * 100.0) as i32;
                                        }
                                        if k == PLAYER_DEVICE_BUTTON_MOVE_LEFT as i32
                                            || k == PLAYER_DEVICE_BUTTON_MOVE_RIGHT as i32
                                        {
                                            i = (self.input.player_device_xy[j as usize][X] * 100.0) as i32;
                                        }
                                        if k == PLAYER_DEVICE_BUTTON_ITEMS_DOWN {
                                            i = self.input.player_device_inventory_down[j as usize] as i32;
                                        }
                                    }
                                }
                            }
                            SYS_ROOMMONSTERTYPE => {
                                // k is the subtype to poll (0-3)...  Used for CPORTAL and CRANDOM to
                                // get the proper monster types...  Subtype refers to the portal's subtype...
                                i = self.mem[self.common.roombuffer + (36 + (k as u32 & 3))] as i32;
                            }
                            SYS_PAYINGCUSTOMER => {
                                // Returns either TRUE or FALSE
                                i = self.engine.paying_customer as i32;
                            }
                            SYS_ENCHANTCURSOR => {
                                // Returns a variety of enchant_cursor info...  k is the subtype...
                                if k == ENCHANT_CURSOR_TARGET {
                                    i = self.script.enchant_cursor_target as i32;
                                } else if k == ENCHANT_CURSOR_TARGET_ITEM {
                                    i = self.script.enchant_cursor_target_item as i32;
                                } else {
                                    i = self.script.enchant_cursor_active as i32;
                                }
                            }
                            SYS_CHARACTERSCRIPTFILE => {
                                // Returns a pointer to the .RUN file for the given character index...
                                // k is the character index...
                                i = self.object.main_character_script_start[(k & (MAX_CHARACTER as i32 - 1)) as usize]
                                    as i32;
                            }
                            SYS_PARTICLESCRIPTFILE => {
                                // Returns a pointer to the .RUN file for the given particle index...
                                // k is the particle index...
                                i = self.object.main_particle_script_start[(k & (MAX_PARTICLE as i32 - 1)) as usize]
                                    as i32;
                            }
                            SYS_MAPROOM => {
                                // Used to get map info...  k is the parameter to read...
                                // j is the room number (only needed for some...)
                                // Top 16 bits of j is sometimes used as additional parameter...
                                let mut m = j >> 16;
                                j &= 65535;
                                if j < self.map.num_map_room as i32 {
                                    if k == MAP_ROOM_SRF {
                                        i = self.model_slot_get_ptr(MAP_ROOM_DATA + j as u32 * 40) as i32;
                                    }
                                    if k == MAP_ROOM_X {
                                        i = (self.mem.u16(MAP_ROOM_DATA + j as u32 * 40 + 4) as i32 - 32768) * 10;
                                    }
                                    if k == MAP_ROOM_Y {
                                        i = (self.mem.u16(MAP_ROOM_DATA + j as u32 * 40 + 6) as i32 - 32768) * 10;
                                    }
                                    if k == MAP_ROOM_DOOR_X || k == MAP_ROOM_DOOR_Y || k == MAP_ROOM_DOOR_Z {
                                        self.mem.set_f32(SCRIPT_MATRIX, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 4, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 8, 0.0);

                                        self.mem.set_f32(SCRIPT_MATRIX + 12, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 16, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 20, 0.0);
                                        if m < 5 {
                                            self.room_find_wall_center(
                                                self.model_slot_get_ptr(MAP_ROOM_DATA + j as u32 * 40),
                                                self.mem.u16(MAP_ROOM_DATA + j as u32 * 40 + 8),
                                                self.mem[MAP_ROOM_DATA + j as u32 * 40 + (24 + m as u32)] as u16,
                                                SCRIPT_MATRIX,
                                                SCRIPT_MATRIX + 12,
                                                self.map.map_room_door_pushback,
                                            );
                                        }
                                        if k == MAP_ROOM_DOOR_X {
                                            i = (self.mem.f32(SCRIPT_MATRIX) * 100.0) as i32;
                                        }
                                        if k == MAP_ROOM_DOOR_Y {
                                            i = (self.mem.f32(SCRIPT_MATRIX + 4) * 100.0) as i32;
                                        }
                                        if k == MAP_ROOM_DOOR_Z {
                                            i = (self.mem.f32(SCRIPT_MATRIX + 8) * 100.0) as i32;
                                        }
                                    }
                                    if k == MAP_ROOM_ROTATION {
                                        i = self.mem.u16(MAP_ROOM_DATA + j as u32 * 40 + 8) as i32;
                                    }
                                    if k == MAP_ROOM_SEED {
                                        i = self.mem[MAP_ROOM_DATA + j as u32 * 40 + 10] as i32;
                                    }
                                    if k == MAP_ROOM_TWSET {
                                        i = self.mem[MAP_ROOM_DATA + j as u32 * 40 + 11] as i32;
                                    }
                                    if k == MAP_ROOM_LEVEL {
                                        i = self.mem[MAP_ROOM_DATA + j as u32 * 40 + 12] as i32;
                                    }
                                    if k == MAP_ROOM_FLAGS || k == MAP_ROOM_UPDATE_FLAGS {
                                        i = self.mem[MAP_ROOM_DATA + j as u32 * 40 + 13] as i32;
                                    }
                                    if k == MAP_ROOM_DIFFICULTY {
                                        i = self.mem[MAP_ROOM_DATA + j as u32 * 40 + 30] as i32;
                                    }
                                    if k == MAP_ROOM_AREA {
                                        i = self.mem[MAP_ROOM_DATA + j as u32 * 40 + 31] as i32;
                                    }
                                    if k == MAP_ROOM_NEXT_ROOM {
                                        m %= 5;
                                        i = self.mem.u16(MAP_ROOM_DATA + j as u32 * 40 + 14 + ((m as u32) << 1)) as i32;
                                    }
                                }
                                if k == MAP_ROOM_NUMBER {
                                    i = self.map.num_map_room as i32;
                                }
                                if k == MAP_ROOM_CURRENT {
                                    i = self.map.map_current_room as i32;
                                }
                                if k == MAP_ROOM_DOOR_SPIN {
                                    // This is set on a call to room_find_wall_center() with pushback set...
                                    i = self.map.map_room_door_spin as i32;
                                }
                                if k == MAP_ROOM_LAST_TOWN {
                                    i = self.map.map_last_town_room as i32;
                                }
                            }
                            SYS_MAPDOOROPEN => {
                                // Used to find if a door is open in the current room...
                                // k is the door number...
                                i = 0;
                                if self.map.map_current_room < self.map.num_map_room && (0..5).contains(&k) {
                                    i = (self.mem[MAP_ROOM_DATA + self.map.map_current_room as u32 * 40 + 29] >> k & 1)
                                        as i32;
                                }
                            }
                            SYS_LOCALPLAYERZ => {
                                // Returns the z level that the camera is lookin' at...
                                i = self.mem.f32(TARGET_XYZ + 8) as i32;
                            }
                            SYS_RESERVECHARACTER => {
                                // Returns main_character_reserve_on for a given character...
                                // j is the character index...
                                i = 0;
                                if j < MAX_CHARACTER as i32 && j >= 0 {
                                    i = self.object.main_character_reserve_on[j as usize] as i32;
                                }
                            }
                            SYS_LUCK => {
                                // Returns the global luck timer...
                                i = self.script.global_luck_timer as i32;
                            }
                            SYS_NETWORKSCRIPT => {
                                // Returns the value of the desired network_script_ variable...
                                // k is the variable number...
                                i = 0;
                                i = if k == NETWORK_SCRIPT_NEWLY_SPAWNED {
                                    self.network.network_script_newly_spawned as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EXTRA_DATA {
                                    self.network.network_script_extra_data as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_REMOTE_INDEX {
                                    self.network.network_script_remote_index as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_NETLIST_INDEX {
                                    self.network.network_script_netlist_index as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_X { self.network.network_script_x as i32 } else { i };
                                i = if k == NETWORK_SCRIPT_Y { self.network.network_script_y as i32 } else { i };
                                i = if k == NETWORK_SCRIPT_Z { self.network.network_script_z as i32 } else { i };
                                i = if k == NETWORK_SCRIPT_FACING {
                                    self.network.network_script_facing as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_ACTION {
                                    self.network.network_script_action as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_TEAM { self.network.network_script_team as i32 } else { i };
                                i = if k == NETWORK_SCRIPT_POISON {
                                    self.network.network_script_poison as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_PETRIFY {
                                    self.network.network_script_petrify as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_ALPHA {
                                    self.network.network_script_alpha as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_DEFLECT {
                                    self.network.network_script_deflect as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_HASTE {
                                    self.network.network_script_haste as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_OTHER_ENCHANT {
                                    self.network.network_script_other_enchant as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQLEFT {
                                    self.network.network_script_eqleft as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQRIGHT {
                                    self.network.network_script_eqright as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQCOL01 {
                                    self.network.network_script_eqcol01 as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQCOL23 {
                                    self.network.network_script_eqcol23 as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQSPEC1 {
                                    self.network.network_script_eqspec1 as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQSPEC2 {
                                    self.network.network_script_eqspec2 as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQHELM {
                                    self.network.network_script_eqhelm as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQBODY {
                                    self.network.network_script_eqbody as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_EQLEGS {
                                    self.network.network_script_eqlegs as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_CLASS {
                                    self.network.network_script_class as i32
                                } else {
                                    i
                                };
                                i = if k == NETWORK_SCRIPT_MOUNT_INDEX {
                                    self.network.network_script_mount_index as i32
                                } else {
                                    i
                                };
                            }
                            SYS_ROOMMETALBOXITEM => {
                                // Returns the room_metal_box_item...
                                i = self.room.room_metal_box_item as i32;
                            }
                            SYS_CAMERAZOOM => {
                                // Returns the current camera zoom level...
                                i = self.display.camera_to_distance as i32;
                            }
                            SYS_CAMERASPIN => {
                                // Returns the current camera spin...
                                i = self.mem.u16(CAMERA_ROTATION_XY) as i32;
                            }
                            SYS_LOAD => {
                                // Check if a file corresponding to the specified load slot exists...
                                self.script.slot = j;
                                self.mem.set_str(FILE, &format!("SAVE{}.DAT", j));
                                fullpath = self.get_path_from_home(FILE);
                                if fullpath == NULL {
                                    fullpath = FILE;
                                }
                                self.script.loadfile = self.fopen(fullpath, "rb");

                                if self.script.loadfile != NULL {
                                    log!("INFO:   SAVE{}.DAT is a valid savefile", self.script.slot);
                                    self.files.close(self.script.loadfile);
                                    i = 1;
                                } else {
                                    log!("INFO:   Couldn't open SAVE{}.DAT", self.script.slot);
                                    i = 0;
                                }
                            }
                            SYS_SCREENPARAMS => {
                                match k {
                                    // real resolution
                                    0 => {
                                        i = self.display.screen_x;
                                    }
                                    1 => {
                                        i = self.display.screen_y;
                                    }
                                    // virtual
                                    2 => {
                                        i = self.display.virtual_x as i32;
                                    }
                                    3 => {
                                        i = self.display.virtual_y as i32;
                                    }
                                    // higher precision
                                    4 => {
                                        i = (self.display.virtual_x as f64 * 256.0) as i32;
                                    }
                                    5 => {
                                        i = (self.display.virtual_y as f64 * 256.0) as i32;
                                    }
                                    _ => {
                                        i = 0;
                                    }
                                }
                            }
                            SYS_PAUSE => {
                                i = self.engine.pause_active as i32;
                            }
                            _ => {
                                i = 1;
                            }
                        }
                        int_stack.push(i);
                    }
                    OPCODE_DEBUGMESSAGE => {
                        // Spits out a debug message...
                        call_address = int_stack.pop() as u32; // String
                        self.message_add(call_address, TEXT_DEBUG, false);
                        int_stack.push(1);
                    }
                    OPCODE_TOFLOAT => {
                        // Transfer a value from the int stack to the float stack
                        f = int_stack.pop() as f32;
                        float_stack.push(f);
                    }
                    OPCODE_TOINT => {
                        // Transfer a value from the float stack to the int stack
                        i = float_stack.pop() as i32;
                        int_stack.push(i);
                    }
                    OPCODE_F_EQUALS => {
                        // Put top value from float stack into the given variable (1 byte extension)
                        f = float_stack.peek();
                        opcode = self.mem[address];
                        address += 1;
                        // Put the data into one of the variables...
                        match opcode & 224 {
                            128 => {
                                // Left operand is an integer variable...
                                int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] = f as i32;
                            }
                            160 => {
                                // It's a property...  Get our memory address from the variable...
                                arg_address = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as u32;

                                // Then get the property number from the extension...
                                opcode = self.mem[address];
                                address += 1;

                                // Offset the arg_address to the correct memory location...
                                arg_address += self.object.property_offset[opcode as usize] as u32;
                                match self.object.property_type[opcode as usize] {
                                    VAR_INT => {
                                        // Change the integer value at arg_address...
                                        self.mem.set_i32(arg_address, f as i32);
                                    }
                                    VAR_FLOAT => {
                                        // Change the float value at arg_address...
                                        self.mem.set_f32(arg_address, f);
                                    }
                                    VAR_BYTE => {
                                        // Change the byte value at arg_address...
                                        self.mem[arg_address] = f as i32 as u8;
                                    }
                                    VAR_WORD => {
                                        // Change the word value at arg_address...
                                        self.mem.set_u16(arg_address, f as i32 as u16);
                                    }
                                    _ => {
                                        // Strings and text can't get a float copied into 'em...
                                        log!(
                                            "ERROR:  Invalid property {}-{} for f_equals command",
                                            opcode,
                                            self.object.property_type[opcode as usize] as char
                                        );
                                    }
                                }
                            }
                            192 => {
                                // Left operand is an float variable...
                                float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] = f;
                            }
                            _ => {
                                // It shouldn't ever get here...
                                log!("ERROR:  Invalid variable {} for f_equals command", opcode);
                            }
                        }
                    }
                    OPCODE_F_ADD => {
                        // Add the top value on the stack to the next to top value
                        f = float_stack.pop();
                        float_stack.apply(|v| v + f);
                    }
                    OPCODE_F_SUBTRACT => {
                        // Subtract the top value on the stack from the next to top value
                        f = float_stack.pop();
                        float_stack.apply(|v| v - f);
                    }
                    OPCODE_F_MULTIPLY => {
                        // Multiply the top value on the stack with the next to top value
                        f = float_stack.pop();
                        float_stack.apply(|v| v * f);
                    }
                    OPCODE_F_DIVIDE => {
                        // Divide the next to top value on the stack by the top value
                        f = float_stack.pop();
                        if f as f64 > 0.0001 || (f as f64) < -0.0001 {
                            float_stack.apply(|v| v / f);
                        }
                    }
                    OPCODE_F_INCREMENT => {
                        // Decrement a variable...  1 byte extension follows...
                        opcode = self.mem[address];
                        address += 1;
                        // Put the data into one of the variables...
                        match opcode & 224 {
                            128 => {
                                // Integer variable...
                                f = {
                                    let t13 = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as f32;
                                    int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] += 1;
                                    t13
                                };
                            }
                            160 => {
                                // It's a property...  Get our memory address from the variable...
                                arg_address = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as u32;

                                // Then get the property number from the extension...
                                opcode = self.mem[address];
                                address += 1;

                                // Offset the arg_address to the correct memory location...
                                arg_address += self.object.property_offset[opcode as usize] as u32;
                                match self.object.property_type[opcode as usize] {
                                    VAR_INT => {
                                        // Change the integer value at arg_address...
                                        f = {
                                            let t14 = self.mem.i32(arg_address) as f32;
                                            self.mem.set_i32(arg_address, self.mem.i32(arg_address) + 1);
                                            t14
                                        };
                                    }
                                    VAR_FLOAT => {
                                        // Change the float value at arg_address...
                                        f = {
                                            let t15 = self.mem.f32(arg_address);
                                            self.mem.set_f32(arg_address, self.mem.f32(arg_address) + 1.0);
                                            t15
                                        };
                                    }
                                    VAR_BYTE => {
                                        // Change the byte value at arg_address...
                                        f = {
                                            let t16 = self.mem[arg_address] as f32;
                                            self.mem[arg_address] += 1;
                                            t16
                                        };
                                    }
                                    VAR_WORD => {
                                        // Change the word value at arg_address...
                                        f = {
                                            let t17 = self.mem.u16(arg_address) as f32;
                                            self.mem.set_u16(arg_address, self.mem.u16(arg_address) + 1);
                                            t17
                                        };
                                    }
                                    _ => {
                                        // No effect on strings and text...
                                        log!("ERROR:  Invalid variable for f_increment command");
                                        f = 0.0;
                                    }
                                }
                            }
                            192 => {
                                // Float variable...
                                f = {
                                    let t18 = float_variable[(opcode & (MAX_VARIABLE - 1)) as usize];
                                    float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] += 1.0;
                                    t18
                                };
                            }
                            _ => {
                                // It shouldn't ever get here...
                                log!("ERROR:  Invalid variable for f_increment command");
                                f = 0.0;
                            }
                        }
                        float_stack.push(f);
                    }
                    OPCODE_F_DECREMENT => {
                        // Decrement a variable...  1 byte extension follows...
                        opcode = self.mem[address];
                        address += 1;
                        // Put the data into one of the variables...
                        match opcode & 224 {
                            128 => {
                                // Integer variable...
                                f = {
                                    let t19 = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as f32;
                                    int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] -= 1;
                                    t19
                                };
                            }
                            160 => {
                                // It's a property...  Get our memory address from the variable...
                                arg_address = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as u32;

                                // Then get the property number from the extension...
                                opcode = self.mem[address];
                                address += 1;

                                // Offset the arg_address to the correct memory location...
                                arg_address += self.object.property_offset[opcode as usize] as u32;
                                match self.object.property_type[opcode as usize] {
                                    VAR_INT => {
                                        // Change the integer value at arg_address...
                                        f = {
                                            let t20 = self.mem.i32(arg_address) as f32;
                                            self.mem.set_i32(arg_address, self.mem.i32(arg_address) - 1);
                                            t20
                                        };
                                    }
                                    VAR_FLOAT => {
                                        // Change the float value at arg_address...
                                        f = {
                                            let t21 = self.mem.f32(arg_address);
                                            self.mem.set_f32(arg_address, self.mem.f32(arg_address) - 1.0);
                                            t21
                                        };
                                    }
                                    VAR_BYTE => {
                                        // Change the byte value at arg_address...
                                        f = {
                                            let t22 = self.mem[arg_address] as f32;
                                            self.mem[arg_address] -= 1;
                                            t22
                                        };
                                    }
                                    VAR_WORD => {
                                        // Change the word value at arg_address...
                                        f = {
                                            let t23 = self.mem.u16(arg_address) as f32;
                                            self.mem.set_u16(arg_address, self.mem.u16(arg_address) - 1);
                                            t23
                                        };
                                    }
                                    _ => {
                                        // No effect on strings and text...
                                        log!("ERROR:  Invalid variable for f_decrement command");
                                        f = 0.0;
                                    }
                                }
                            }
                            192 => {
                                // Float variable...
                                f = {
                                    let t24 = float_variable[(opcode & (MAX_VARIABLE - 1)) as usize];
                                    float_variable[(opcode & (MAX_VARIABLE - 1)) as usize] -= 1.0;
                                    t24
                                };
                            }
                            _ => {
                                // It shouldn't ever get here...
                                log!("ERROR:  Invalid variable for f_decrement command");
                                f = 0.0;
                            }
                        }
                        float_stack.push(f);
                    }
                    OPCODE_F_ISEQUAL => {
                        // Leave a one on the stack if the top two values are equal
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e == f) as i32);
                    }
                    OPCODE_F_ISNOTEQUAL => {
                        // Leave a one on the stack if the top two values are not equal
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e != f) as i32);
                    }
                    OPCODE_F_ISGREATEREQUAL => {
                        // Leave a one on the stack if the next to top >= top value on the stack
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e >= f) as i32);
                    }
                    OPCODE_F_ISLESSEREQUAL => {
                        // Leave a one on the stack if the next to top <= top value on the stack
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e <= f) as i32);
                    }
                    OPCODE_F_ISGREATER => {
                        // Leave a one on the stack if the next to top > top value on the stack
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e > f) as i32);
                    }
                    OPCODE_F_ISLESSER => {
                        // Leave a one on the stack if the next to top < top value on the stack
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e < f) as i32);
                    }
                    OPCODE_F_LOGICALAND => {
                        // Leave a one on the stack if both of the values are positive
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e != 0.0 && f != 0.0) as i32);
                    }
                    OPCODE_F_LOGICALOR => {
                        // Leave a one on the stack if either of the values are positive
                        f = float_stack.pop();
                        e = float_stack.pop();
                        int_stack.push((e != 0.0 || f != 0.0) as i32);
                    }
                    OPCODE_F_LOGICALNOT => {
                        // Perform a logical not of the top value on the stack
                        f = float_stack.pop();
                        int_stack.push(!(f != 0.0) as i32);
                    }
                    OPCODE_F_NEGATE => {
                        // Negates the top value on the stack
                        float_stack.apply(|v| -v);
                    }
                    OPCODE_STRING => {
                        // Returns a pointer to a string...
                        opcode = int_stack.pop() as u8;
                        int_stack.push(run_string((opcode & (MAX_STRING - 1)) as u32) as i32);
                    }
                    OPCODE_STRINGGETNUMBER => {
                        // Returns the first decimal value found in a string...
                        call_address = int_stack.pop() as u32;
                        if let Some(t25) = self.mem.scan_int(call_address) {
                            i = t25;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_STRINGCLEAR => {
                        // Clears a given string...  Should not be used with token strings...
                        call_address = int_stack.pop() as u32;
                        self.mem[call_address] = 0;
                        int_stack.push(1);
                    }
                    OPCODE_STRINGCLEARALL => {
                        // Clears all of the string variables...
                        i = 0;
                        while i < MAX_STRING as i32 {
                            self.mem[run_string(i as u32)] = 0;
                            i += 1;
                        }
                        int_stack.push(1);
                    }
                    OPCODE_STRINGAPPEND => {
                        // Appends some data to a string variable...
                        let mut k = int_stack.pop(); // max destination size
                        arg_address = int_stack.pop() as u32; // source
                        call_address = int_stack.pop() as u32; // destination

                        // Now read the values...
                        k -= 1;
                        let mut j = self.mem.strlen(call_address);
                        while j < k && self.mem[arg_address] != 0 {
                            self.mem[call_address + j as u32] = self.mem[arg_address];
                            arg_address += 1;
                            j += 1;
                        }
                        self.mem[call_address + j as u32] = 0;
                        int_stack.push(1);
                    }
                    OPCODE_STRINGCOMPARE => {
                        // Returns TRUE if the strings match
                        arg_address = int_stack.pop() as u32; // String 2
                        call_address = int_stack.pop() as u32; // String 1

                        // Now compare the values...
                        while self.mem[arg_address] == self.mem[call_address] && self.mem[arg_address] != 0 {
                            arg_address += 1;
                            call_address += 1;
                        }
                        if self.mem[arg_address] == 0 && self.mem[call_address] == 0 {
                            int_stack.push(1);
                        } else {
                            int_stack.push(0);
                        }
                    }
                    OPCODE_STRINGLENGTH => {
                        // Returns the length of the string
                        call_address = int_stack.pop() as u32; // String
                        int_stack.push(self.mem.strlen(call_address));
                    }
                    OPCODE_STRINGCHOPLEFT => {
                        // Chops some characters off the left side of a string
                        let j = int_stack.pop(); // Amount to chop
                        call_address = int_stack.pop() as u32; // String

                        // Stick a null terminator at the end...
                        i = self.mem.strlen(call_address);
                        if i > j {
                            // Copy data from further ahead back to the start of the string...
                            arg_address = call_address + j as u32;
                            while self.mem[arg_address] != 0 {
                                self.mem[call_address] = self.mem[arg_address];
                                arg_address += 1;
                                call_address += 1;
                            }
                        }
                        self.mem[call_address] = 0;

                        int_stack.push(1);
                    }
                    OPCODE_STRINGCHOPRIGHT => {
                        // Chops some characters off the right side of a string
                        let j = int_stack.pop(); // Amount to chop
                        call_address = int_stack.pop() as u32; // String

                        // Stick a null terminator at the end...
                        i = self.mem.strlen(call_address);
                        if i > j {
                            self.mem[call_address + i as u32 - j as u32] = 0;
                        } else {
                            self.mem[call_address] = 0;
                        }
                        int_stack.push(1);
                    }
                    OPCODE_STRINGRANDOMNAME => {
                        // Prints a random name from a datafile into a given string location
                        arg_address = int_stack.pop() as u32; // File data
                        call_address = int_stack.pop() as u32; // Place to write
                        arg_address = self.random_name(arg_address);

                        // Copy the name into the string...  Should be safe to copy all 16 bytes...
                        self.mem.copy(call_address, arg_address, 16);
                        int_stack.push(1);
                    }
                    OPCODE_STRINGSANITIZE => {
                        // Removes naughty language from a string
                        // !!!BAD!!!
                        // !!!BAD!!!  Make this work (need for player names & chat text)...  (Chat text done automagically?)
                        // !!!BAD!!!
                        log!("ERROR:   StringSanitize()");
                    }
                    OPCODE_NETWORKMESSAGE => {
                        // Spits a string into the message buffer...
                        i = int_stack.pop(); // Speaker's class
                        call_address = int_stack.pop() as u32; // Message string
                        arg_address = int_stack.pop() as u32; // Speaker name string
                        self.network_send_chat(i as u8, arg_address, call_address);
                        int_stack.push(1);
                    }
                    OPCODE_STRINGLANGUAGE => {
                        // Gives a string from the current .LAN file...  Multilingual support...
                        let mut j = int_stack.pop(); // Index requested
                        if j <= self.engine.user_language_phrases && j > 0 {
                            call_address =
                                self.engine.language_file[self.engine.user_language as usize] + ((j as u32) << 2) + 1;
                            j = self.mem[call_address] as i32;
                            j <<= 8;
                            call_address += 1;
                            j += self.mem[call_address] as i32;
                            j <<= 8;
                            call_address += 1;
                            j += self.mem[call_address] as i32;
                            j += self.engine.language_file[self.engine.user_language as usize] as i32;
                        } else {
                            j = BAD_STRING as i32;
                        }
                        int_stack.push(j);
                    }
                    OPCODE_STRINGUPPERCASE => {
                        // Makes a string uppercase
                        call_address = int_stack.pop() as u32; // String
                        self.make_uppercase(call_address);
                        int_stack.push(1);
                    }
                    OPCODE_STRINGAPPENDNUMBER => {
                        // Appends a number to the end of a string...
                        let mut k = int_stack.pop(); // String length
                        let mut j = int_stack.pop(); // Number to append
                        call_address = int_stack.pop() as u32; // String

                        // Generate the number string...  Backwards...
                        let mut m: i32 = 0;
                        opcode = 0;
                        if j < 0 {
                            opcode = b'-';
                            j = -j;
                        } else if j == 0 {
                            opcode = b'0';
                        }
                        while j > 0 {
                            self.script.number_string[m as usize] = (j % 10) as u8 + b'0';
                            j /= 10;
                            m += 1;
                        }

                        // Append the number string to the string...
                        if opcode != 0 {
                            self.script.number_string[m as usize] = opcode;
                            m += 1;
                        }
                        i = self.mem.strlen(call_address);
                        k -= 1;
                        while m > 0 && i < k {
                            m -= 1;
                            self.mem[call_address + i as u32] = self.script.number_string[m as usize];
                            i += 1;
                        }
                        self.mem[call_address + i as u32] = 0;

                        int_stack.push(1);
                    }
                    OPCODE_CALLFUNCTION => {
                        // Read in the addresses...
                        {
                            let file_num = self.sdf_read_unsigned_int(address + 12);
                            file_address =
                                if file_num < 65535 { self.sdf_get_file_data(file_num as i32) } else { NULL };
                            let call_off = self.sdf_read_unsigned_int(address);
                            call_address =
                                if call_off != 0 && file_address != NULL { file_address + call_off } else { NULL };
                            let return_off = self.sdf_read_unsigned_int(address + 4);
                            return_address = file_start + return_off;
                            let arg_off = self.sdf_read_unsigned_int(address + 8);
                            arg_address =
                                if arg_off != 0 && file_address != NULL { file_address + arg_off } else { NULL };
                        }

                        // Count args in argument list...
                        num_int_args = 0;
                        num_float_args = 0;
                        opcode = self.mem[arg_address];
                        while opcode != 0 {
                            if opcode == VAR_INT {
                                num_int_args += 1;
                            } else {
                                num_float_args += 1;
                            }
                            arg_address += 1;
                            opcode = self.mem[arg_address];
                        }

                        // Decrease stacks as if we were popping args
                        int_stack.drop(num_int_args);
                        float_stack.drop(num_float_args);

                        //  Old code didn't wrap edge
                        // Copy arguments to a seperate data area...  Needed in case the stack header
                        // is lying on the edge, about to wrap around, and some of the arguments fall
                        // on one side, some on the other...  Otherwise we could just use the stacks
                        // as they are...
                        for opcode in 0..num_int_args {
                            self.mem.set_i32(int_argument + opcode as u32 * 4, int_stack.above(opcode));
                        }
                        for opcode in 0..num_float_args {
                            self.mem.set_f32(float_argument + opcode as u32 * 4, float_stack.above(opcode));
                        }

                        // Call function with information about the arguments it was given...
                        if call_address != NULL {
                            if self.run_script(
                                call_address,
                                file_address,
                                num_int_args,
                                int_argument,
                                num_float_args,
                                float_argument,
                            ) {
                                // The subfunction returned an int...  Push it onto the stack...
                                int_stack.push(self.script.return_int);
                            } else {
                                // The subfunction returned a float...  Push it onto the stack...
                                float_stack.push(self.script.return_float);
                            }
                        //  Old code...  Didn't wrap around edge...
                        } else {
                            // Not the best way to handle an error...
                            int_stack.push(0);
                            float_stack.push(0.0);
                        }

                        // Now jump to our next opcode
                        address = return_address;
                    }
                    OPCODE_RETURNINT => {
                        // End of the script, but may return values for recursion
                        self.script.return_int = int_stack.pop();
                        return_int_is_set = true;
                        keepgoing = 0;
                    }
                    OPCODE_RETURNFLOAT => {
                        // End of the script, but may return values for recursion
                        self.script.return_float = float_stack.pop();
                        return_int_is_set = false;
                        keepgoing = 0;
                    }
                    OPCODE_IFFALSEJUMP => {
                        // Go to a new read address if the top integer isn't TRUE...
                        i = int_stack.pop();
                        if i != 0 {
                            // Stay where we are...
                            address += 2;
                        } else {
                            // Skip to where the jump says to go
                            address = file_start + self.sdf_read_unsigned_short(address) as u32;
                        }
                    }
                    OPCODE_JUMP => {
                        // Go to a new read address...
                        address = file_start + self.sdf_read_unsigned_short(address) as u32;
                    }
                    OPCODE_SQRT => {
                        // Return the square root of the top float value...
                        float_stack.apply(sqrt);
                    }
                    OPCODE_FILEOPEN => {
                        // Returns the starting location of the given file...
                        // Converts "TEST.TXT" into "FILE:TEST.TXT"
                        // Returns NULL if not found...
                        // Used for dynamic file opening (for tools)...
                        // Very slow...  Should not be used for game things...
                        i = int_stack.pop(); // mode
                        call_address = int_stack.pop() as u32; // Filename string
                        if i == FILE_EXPORT {
                            self.sdf_export_file(call_address, NULL);
                        }
                        if i == FILE_IMPORT {
                            self.sdf_add_file(call_address, NULL);
                        }
                        if i == FILE_DELETE {
                            self.sdf_delete_file(call_address);
                        }
                        if i == FILE_MAKENEW {
                            self.sdf_new_file(call_address);
                        }

                        call_address = self.sdf_find_index(call_address);
                        if call_address != NULL {
                            if i == FILE_SIZE {
                                call_address = self.sdf_read_unsigned_int(call_address + 4) & 0x00ffffff;
                            } else {
                                call_address = self.sdf_index_get_data(call_address);
                            }
                        }
                        int_stack.push(call_address as i32);
                    }
                    OPCODE_FILEREADBYTE => {
                        // Returns a value from a file...  File must exist and be big enough...
                        let j = int_stack.pop(); // Offset
                        call_address = int_stack.pop() as u32; // File/String start

                        // Figure where we're reading from...
                        int_stack.push(self.mem[call_address + j as u32] as i32);
                    }
                    OPCODE_FILEWRITEBYTE => {
                        // Writes a value to a file...  File must exist and be big enough...
                        opcode = int_stack.pop() as u8; // Value
                        i = int_stack.pop(); // Offset
                        call_address = int_stack.pop() as u32; // File/String start
                        call_address += i as u32;
                        self.mem[call_address] = opcode;
                        int_stack.push(1);
                    }
                    OPCODE_FILEINSERT => {
                        if DEVTOOL {
                            let j = int_stack.pop(); // Bytes to insert
                            arg_address = int_stack.pop() as u32; // Data to insert
                            i = int_stack.pop(); // Offset into file
                            call_address = int_stack.pop() as u32; // File data
                            call_address += i as u32;
                            int_stack.push(self.sdf_insert_data(call_address, arg_address, j) as i32);
                        }
                    }
                    OPCODE_SPAWN => {
                        // Creates a new object and returns a pointer to its data (for property access)
                        call_address = int_stack.pop() as u32; // Script start
                        self.script.script_temp_e = float_stack.pop(); // z
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x
                        opcode = int_stack.pop() as u8; // type

                        arg_address = self.script.current_object_data; // Backup...
                        let j = self.script.current_object_item as i32; // Backup...
                        if call_address == NULL {
                            // No .RUN file given, assume duplicate of current...  Makes spawning particles easier...
                            call_address = file_start;
                        }
                        i = self.obj_spawn(opcode, e, f, self.script.script_temp_e, call_address, 65535) as i32;
                        if opcode == CHARACTER {
                            // Set the current frame to be the first frame of the current action...
                            self.script.current_object_data = i as u32;
                            if self.script.current_object_data != NULL {
                                call_address = self.model_slot_get_ptr(self.script.current_object_data + 256);
                                if call_address != NULL {
                                    file_address = call_address
                                        + 6
                                        + ((self.mem[self.script.current_object_data + 65] as u32) << 1);
                                    self.mem.set_u16(self.script.current_object_data + 178, self.mem.u16(file_address));
                                    if self.mem.u16(self.script.current_object_data + 178) == 65535 {
                                        // Desired action from Spawn() not found, so default to stand action...
                                        self.mem[self.script.current_object_data + 65] = ACTION_STAND;
                                        self.mem[self.script.current_object_data + 66] = ACTION_STAND;
                                        file_address = call_address
                                            + 6
                                            + ((self.mem[self.script.current_object_data + 65] as u32) << 1);
                                        self.mem
                                            .set_u16(self.script.current_object_data + 178, self.mem.u16(file_address));
                                    }
                                }
                            }
                        }
                        self.script.current_object_item = j as u16; // Restore...
                        self.script.current_object_data = arg_address; // Restore...
                        int_stack.push(i);
                    }
                    OPCODE_GOPOOF => {
                        // Ends the script like a return and destroys the current object...
                        i = int_stack.pop(); // Type
                        if i == POOF_SELF {
                            self.obj_destroy(self.script.current_object_data);
                            self.script.return_int = 0;
                            return_int_is_set = true;
                            keepgoing = 0;
                        }
                        if i == POOF_TARGET {
                            i = self.mem.u16(self.script.current_object_data + 62) as i32;
                            if i < MAX_CHARACTER as i32 {
                                self.obj_destroy(character_ptr(i as u32));
                            }
                        }
                        if i == POOF_ALL_OTHER_WINDOWS {
                            // Destroy all windows, except self (for menus)
                            i = 0;
                            while i < self.object.main_used_window_count as i32 {
                                let j = self.object.main_window_order[i as usize] as i32;
                                call_address = window_ptr(j as u32);
                                if call_address != self.script.current_object_data {
                                    self.obj_destroy(call_address);
                                } else {
                                    i += 1;
                                }
                            }
                        }
                        if i == WARN_ALL_OTHER_WINDOWS {
                            // Give an Event() to all windows, except self (for menus)...
                            // Since windows don't have an event byte, it's assumed that
                            // the event function means that they're gonna be poof'd soon...
                            i = 0;
                            while i < self.object.main_used_window_count as i32 {
                                let j = self.object.main_window_order[i as usize] as i32;
                                if window_ptr(j as u32) != self.script.current_object_data {
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(
                                        self.object.main_window_script_start[j as usize],
                                        FAST_FUNCTION_EVENT,
                                        window_ptr(j as u32),
                                    );
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                                i += 1;
                            }
                        }
                        if i == POOF_STUCK_PARTICLES || i == POOF_TARGET_STUCK_PARTICLES {
                            // Find the character we're dealin' with...
                            if i == POOF_STUCK_PARTICLES {
                                if self.script.current_object_data >= character_ptr(0)
                                    && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                                {
                                    i = (self.script.current_object_data - character_ptr(0)) as i32 / CHARACTER_SIZE;
                                    i &= MAX_CHARACTER as i32 - 1;
                                }
                            } else {
                                i = self.mem.u16(self.script.current_object_data + 62) as i32;
                            }
                            if i < MAX_CHARACTER as i32 {
                                // Destroy all of the particles that are stuck to this character...
                                for j in 0..MAX_PARTICLE as i32 {
                                    if self.object.main_particle_on[j as usize] != 0
                                        && self.mem.u16(particle_ptr(j as u32) + 60) & PART_STUCK_ON != 0
                                        && self.mem.u16(particle_ptr(j as u32) + 86) as i32 == i
                                    {
                                        self.object.main_unused_particle_count += 1;
                                        self.object.main_particle_on[j as usize] = 0;
                                    }
                                }
                            }
                        }
                        if i == POOF_ALL_PARTICLES {
                            self.obj_poof_all(PARTICLE);
                            self.script.enchant_cursor_active = false;
                        }
                        if i == POOF_ALL_CHARACTERS {
                            self.obj_poof_all(CHARACTER);
                            self.script.enchant_cursor_active = false;
                        }
                    }
                    OPCODE_DISMOUNT => {
                        // Knock the rider off its mount...
                        // Make sure we're dealin' with a character...
                        if self.script.current_object_data >= character_ptr(0)
                            && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                        {
                            // Figger if mount is kickin' rider off, or if rider is jumpin' off...
                            let mut j = ((self.script.current_object_data - character_ptr(0)) as i32 / CHARACTER_SIZE)
                                & (MAX_CHARACTER as i32 - 1);
                            i = self.mem.u16(self.script.current_object_data + 106) as i32;
                            if i >= MAX_CHARACTER as i32 {
                                // Self.rider is invalid, so current char must be the rider jumpin' off the mount...
                                i = j;
                                j = self.mem.u16(self.script.current_object_data + 164) as i32;
                            }

                            // i should be rider and j should be mount...
                            if i < MAX_CHARACTER as i32
                                && j < MAX_CHARACTER as i32
                                && self.object.main_character_on[i as usize] != 0
                                && self.object.main_character_on[j as usize] != 0
                            {
                                call_address = self.script.current_object_data;
                                self.script.script_temp_i = self.script.current_object_item as i32;
                                self.mem[character_ptr(i as u32) + 67] = EVENT_DISMOUNTED;
                                self.fast_run_script(
                                    self.object.main_character_script_start[i as usize],
                                    FAST_FUNCTION_EVENT,
                                    character_ptr(i as u32),
                                );
                                self.mem[character_ptr(j as u32) + 67] = EVENT_DISMOUNTED;
                                self.fast_run_script(
                                    self.object.main_character_script_start[j as usize],
                                    FAST_FUNCTION_EVENT,
                                    character_ptr(j as u32),
                                );
                                self.script.current_object_data = call_address;
                                self.script.current_object_item = self.script.script_temp_i as u16;
                                self.mem.set_u16(character_ptr(i as u32) + 106, 65535);
                                self.mem.set_u16(character_ptr(i as u32) + 164, 65535);
                                self.mem.set_u16(character_ptr(j as u32) + 106, 65535);
                                self.mem.set_u16(character_ptr(j as u32) + 164, 65535);

                                // Set actions & velocities for rider...
                                self.mem[character_ptr(i as u32) + 65] = ACTION_JUMP_BEGIN;
                                self.mem[character_ptr(i as u32) + 66] = ACTION_JUMP;
                                if self.mem.u16(character_ptr(i as u32) + 60) & CHAR_IN_WATER != 0 {
                                    // Rider is in water, so make sure we don't get stuck unable to dismount...
                                    self.mem.set_u16(character_ptr(i as u32) + 166, 30);
                                }

                                self.mem.set_u16(
                                    character_ptr(i as u32) + 60,
                                    self.mem.u16(character_ptr(i as u32) + 60) | CHAR_FALL_ON,
                                );
                                self.mem.set_f32(character_ptr(i as u32) + 24, 0.0);
                                self.mem.set_f32(character_ptr(i as u32) + 28, 0.0);
                                self.mem.set_f32(character_ptr(i as u32) + 32, 0.65);

                                // Make sure rider isn't flag'd to stand on platform (in case mount is also a platform)
                                self.mem.set_u16(
                                    character_ptr(i as u32) + 60,
                                    self.mem.u16(character_ptr(i as u32) + 60) & !CHAR_ON_PLATFORM,
                                );
                            }
                        }
                    }
                    OPCODE_ROLLDICE => {
                        // Return the result of a random dice roll...
                        let j = int_stack.pop(); // Sides on dice
                        i = int_stack.pop(); // Number of dice
                        i = self.random_dice(i as u8, j as u16) as i32;
                        int_stack.push(i);
                    }
                    OPCODE_PLAYSOUND => {
                        // Plays a sound
                        let mut j = int_stack.pop(); // Volume
                        i = int_stack.pop(); // Pitch skip
                        call_address = int_stack.pop() as u32; // Raw file start

                        // Setup volume and pan...
                        opcode = 128; // Pan
                        if (self.script.current_object_data >= character_ptr(0)
                            && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1))
                            || (self.script.current_object_data >= particle_ptr(0)
                                && self.script.current_object_data <= particle_ptr(MAX_PARTICLE as u32 - 1))
                        {
                            // We're dealing with a character or particle, so do volume falloff with distance...
                            e = self.mem.f32(self.script.current_object_data) - self.mem.f32(TARGET_XYZ);
                            f = self.mem.f32(self.script.current_object_data + 4) - self.mem.f32(TARGET_XYZ + 4);
                            self.script.script_temp_e =
                                self.mem.f32(self.script.current_object_data + 8) - self.mem.f32(TARGET_XYZ + 8);
                            self.script.script_temp_e =
                                e * e + f * f + self.script.script_temp_e * self.script.script_temp_e;

                            // Should be full volume at 50 feet...
                            self.script.script_temp_e = j as f32 * 2500.0 / self.script.script_temp_e;
                            self.script.script_temp_e = self.script.script_temp_e.max(0.0).min(j as f32);
                            j = self.script.script_temp_e as i32 as u8 as i32;

                            // Now figger pan based on side dot...
                            self.script.script_temp_e = 128.0
                                + (self.display.camera_side_xyz[X] * e + self.display.camera_side_xyz[Y] * f) * 5.0;
                            self.script.script_temp_e = self.script.script_temp_e.max(0.0).min(255.0);
                            opcode = self.script.script_temp_e as i32 as u8;
                        }

                        self.play_sound(
                            0,
                            call_address,
                            ((j as u8 as i32 * self.sound.master_sfx_volume as i32) >> 8) as u8,
                            opcode,
                            i as u16,
                            NULL,
                        );
                        int_stack.push(1);
                    }
                    OPCODE_PLAYMEGASOUND => {
                        // Plays a sound in a fully specified way
                        arg_address = int_stack.pop() as u32; // Loop data
                        opcode = int_stack.pop() as u8; // Pan
                        let j = int_stack.pop(); // Volume
                        i = int_stack.pop(); // Pitch skip
                        call_address = int_stack.pop() as u32; // Raw file start

                        let m = self.sound.music_tempo;
                        self.sound.music_tempo = 1378; // Duration in 16th seconds...
                        self.play_sound(
                            0,
                            call_address,
                            ((j as u8 as i32 * self.sound.master_sfx_volume as i32) >> 8) as u8,
                            opcode,
                            i as u16,
                            arg_address,
                        );
                        self.sound.music_tempo = m;
                        int_stack.push(1);
                    }
                    OPCODE_DISTANCESOUND => {
                        // Changes the volume of an infinite looped sound, based on distance to camera
                        i = int_stack.pop(); // Channel

                        // !!!BAD!!!
                        // !!!BAD!!!  Finish me...  Distance check for new_volume...  All new_volume stuff should be taken care of...  Just set i and j correctly depending on distance (instead of hacked into argument)...
                        // !!!BAD!!!
                        opcode = i as u8 & (MAX_CHANNEL - 1); // Channel
                        i >>= 6; // Left volume
                        let j = i; // Right volume
                        if (self.sound.channel_new_volume[opcode as usize][LEFT] as i32) < i {
                            self.sound.channel_new_volume[opcode as usize][LEFT] = i as u8;
                        }
                        if (self.sound.channel_new_volume[opcode as usize][RIGHT] as i32) < j {
                            self.sound.channel_new_volume[opcode as usize][RIGHT] = j as u8;
                        }
                        int_stack.push(1);
                    }
                    OPCODE_PLAYMUSIC => {
                        // Plays a music file
                        opcode = int_stack.pop() as u8; // Mode
                        i = int_stack.pop(); // Start time
                        call_address = int_stack.pop() as u32; // Mus file start
                        self.play_music(call_address, i as u16, opcode);
                        int_stack.push(1);
                    }
                    OPCODE_UPDATEFILES => {
                        // Begins the file update process...
                        opcode = int_stack.pop() as u8; // Mode
                        if opcode == UPDATE_END {
                            if self.datafile.update_performed {
                                // Unload all of the textures from the graphics card
                                self.display_unload_all_textures();

                                // Stop playing any sounds
                                self.sound_reset_channels();

                                // Decompress any changed data files (ogg, jpg, pcx, etc...)  Overwrites old RAW and RGB and EKO files...
                                self.sdf_decode(SDF_FLAG_WAS_UPDATED, false);
                                self.ddd_magic_update_thing(SDF_FLAG_WAS_UPDATED);
                                self.render_crunch_all(SDF_FLAG_WAS_UPDATED);
                                if !DEVTOOL {
                                    self.compiler.compiler_error = false;
                                }
                                while !self.src_stage_compile(SRC_FUNCTIONIZE, SDF_ALL) {}

                                // Twiddle this and that
                                self.datafile.update_active = false;
                                self.sdf_flag_clear(SDF_FLAG_WAS_UPDATED);
                                self.message.sanitize_file = NULL;
                                if !DEVTOOL {
                                    self.message_reset();
                                }
                                self.message_setup();

                                // Update addresses so things don't explode...
                                self.damage_setup();
                                self.display_kanji_setup();

                                // Find and run LANGUAGE.Setup() and ITEMREG.Setup()...
                                arg_address = self.sdf_find_filetype("LANGUAGE", SDF_FILE_IS_RUN);
                                if arg_address != NULL {
                                    arg_address = self.sdf_index_get_data(arg_address);
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(arg_address, FAST_FUNCTION_SETUP, self.common.mainbuffer);
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }
                                arg_address = self.sdf_find_filetype("ITEMREG", SDF_FILE_IS_RUN);
                                if arg_address != NULL {
                                    arg_address = self.sdf_index_get_data(arg_address);
                                    call_address = self.script.current_object_data;
                                    self.script.script_temp_i = self.script.current_object_item as i32;
                                    self.fast_run_script(arg_address, FAST_FUNCTION_SETUP, self.common.mainbuffer);
                                    self.script.current_object_data = call_address;
                                    self.script.current_object_item = self.script.script_temp_i as u16;
                                }

                                // Reload the new textures
                                self.display_load_all_textures();
                            }
                        } else if opcode == UPDATE_RECOMPILE {
                            // Get script names for each object
                            self.obj_recompile_start();

                            // Recompile all of the SRC files that've been updated...
                            crate::logfile::reset_errors();
                            self.src_define_setup();
                            self.compiler.compiler_error = false;
                            self.src_stage_compile(SRC_HEADERIZE, SDF_FLAG_WAS_UPDATED);
                            self.src_stage_compile(SRC_COMPILERIZE, SDF_FLAG_WAS_UPDATED);

                            // Relink the RUN files...
                            while !self.src_stage_compile(SRC_FUNCTIONIZE, SDF_ALL) {}
                            self.damage_setup(); // Need to keep track of PNUMBER.RUN...

                            // Fill in the object script addresses based on the names...
                            self.obj_recompile_end();
                            keepgoing = 0;

                            // Find and run LANGUAGE.Setup() and ITEMREG.Setup()...
                            arg_address = self.sdf_find_filetype("LANGUAGE", SDF_FILE_IS_RUN);
                            if arg_address != NULL {
                                arg_address = self.sdf_index_get_data(arg_address);
                                call_address = self.script.current_object_data;
                                self.script.script_temp_i = self.script.current_object_item as i32;
                                self.fast_run_script(arg_address, FAST_FUNCTION_SETUP, self.common.mainbuffer);
                                self.script.current_object_data = call_address;
                                self.script.current_object_item = self.script.script_temp_i as u16;
                            }
                            arg_address = self.sdf_find_filetype("ITEMREG", SDF_FILE_IS_RUN);
                            if arg_address != NULL {
                                arg_address = self.sdf_index_get_data(arg_address);
                                call_address = self.script.current_object_data;
                                self.script.script_temp_i = self.script.current_object_item as i32;
                                self.fast_run_script(arg_address, FAST_FUNCTION_SETUP, self.common.mainbuffer);
                                self.script.current_object_data = call_address;
                                self.script.current_object_item = self.script.script_temp_i as u16;
                            }
                        } else if opcode == UPDATE_SDFSAVE {
                            // Save the datafile
                            self.sdf_save(SDF_PATH);
                        } else if opcode == UPDATE_SDFREORGANIZE {
                            // Reorganize the datafile
                            self.sdf_reorganize_index();
                        } else {
                            // Reload all of the textures...
                            self.display_unload_all_textures();
                            self.display_load_all_textures();
                        }
                    }
                    OPCODE_SIN => {
                        e = float_stack.pop(); // angle from 0 to 360...
                        e = self.common.sine_table[((e * 182.04444) as i32 as u16 >> 4) as usize];
                        float_stack.push(e);
                    }
                    OPCODE_ACQUIRETARGET => {
                        // Should only be called by particles or characters...
                        self.script.script_temp_e = float_stack.pop(); // Radius...
                        call_address = int_stack.pop() as u32; // Script File pointer...
                        let j = int_stack.pop(); // Flags...

                        self.script.script_temp_i = MAX_CHARACTER as i32; // The best character we've found...
                        self.script.script_temp_e = self.script.script_temp_e * self.script.script_temp_e; // The best distance we've found...  Square'd actually...
                        self.script.script_temp_f = self.script.script_temp_e; // The original radius square'd...
                        i = 0;
                        while i < MAX_CHARACTER as i32 {
                            // Is this character on?
                            if self.object.main_character_on[i as usize] != 0 {
                                arg_address = character_ptr(i as u32);

                                // First check team...
                                if (self.mem[arg_address + 78] == TEAM_NEUTRAL && j & ACQUIRE_SEE_NEUTRAL != 0)
                                    || (self.mem[arg_address + 78] > TEAM_NEUTRAL
                                        && self.mem[arg_address + 78] != self.mem[self.script.current_object_data + 78]
                                        && j & ACQUIRE_SEE_ENEMY != 0)
                                    || (self.mem[arg_address + 78] == self.mem[self.script.current_object_data + 78]
                                        && j & ACQUIRE_SEE_FRIENDLY != 0)
                                {
                                    // Team is valid...  Now check specified script...
                                    if call_address == NULL
                                        || self.object.main_character_script_start[i as usize] == call_address
                                    {
                                        // Script is okay or not specified...  But let's check for some other miscellaneous stuff...
                                        if self.mem[arg_address + 65] != ACTION_RIDE
                                            && self.mem.u16(arg_address + 170) < 1000
                                            && (j & ACQUIRE_IGNORE_COLLISION != 0
                                                || self.mem.u16(arg_address + 60) & CHAR_NO_COLLISION == 0)
                                        {
                                            // Check for mimic hiding...
                                            if !(self.mem[arg_address + 105] & VIRTUE_FLAG_STILL_HIDE != 0
                                                && self.mem[arg_address + 65] == ACTION_STAND)
                                                || j & ACQUIRE_SEE_INVISIBLE != 0
                                            {
                                                // Limit to open mounts if that's what we're after...
                                                if (self.mem.u16(arg_address + 60) & CHAR_CAN_BE_MOUNTED != 0
                                                    && self.mem.u16(arg_address + 42) == 0
                                                    && self.mem[arg_address + 66] != ACTION_KNOCK_OUT
                                                    && self.mem.u16(arg_address + 106) >= MAX_CHARACTER)
                                                    || j & ACQUIRE_OPEN_MOUNT_ONLY == 0
                                                {
                                                    // Limit to standing characters if that's what we're after...
                                                    if self.mem[arg_address + 65] < ACTION_KNOCK_OUT_BEGIN
                                                        || self.mem[arg_address + 65] > ACTION_KNOCK_OUT_END
                                                        || j & ACQUIRE_STANDING_ONLY == 0
                                                    {
                                                        // Looks like a valid character, but is it in front of us (or can we see behind us)?
                                                        e = self.mem.f32(arg_address)
                                                            - self.mem.f32(self.script.current_object_data);
                                                        f = self.mem.f32(arg_address + 4)
                                                            - self.mem.f32(self.script.current_object_data + 4);
                                                        self.script.script_temp_j = j & ACQUIRE_SEE_BEHIND;
                                                        if self.script.current_object_data >= character_ptr(0)
                                                            && self.script.current_object_data
                                                                <= character_ptr(MAX_CHARACTER as u32 - 1)
                                                        {
                                                            // We're dealing with a character, so do a dot product with our matrix...
                                                            self.script.script_temp_j |= (e * self
                                                                .mem
                                                                .f32(self.script.current_object_data + 120)
                                                                + f * self
                                                                    .mem
                                                                    .f32(self.script.current_object_data + 124)
                                                                > 0.0)
                                                                as i32;
                                                            // Also make sure we don't return our own mount or ourself...
                                                            if i == self.mem.u16(self.script.current_object_data + 164)
                                                                as i32
                                                                || arg_address == self.script.current_object_data
                                                            {
                                                                self.script.script_temp_j = 0;
                                                            }
                                                        } else {
                                                            // We're dealing with a particle, so dot with our velocity vector...
                                                            self.script.script_temp_j |=
                                                                (e * self.mem.f32(self.script.current_object_data + 24)
                                                                    + f * self
                                                                        .mem
                                                                        .f32(self.script.current_object_data + 28)
                                                                    > 0.0)
                                                                    as i32;
                                                        }
                                                        if self.script.script_temp_j != 0 {
                                                            // It's either in front of us, or we've got wrap-around eyes...
                                                            e = e * e + f * f;
                                                            if !(self.mem[arg_address + 79] > 100
                                                                || j & ACQUIRE_SEE_INVISIBLE != 0)
                                                            {
                                                                // Our target is invisible, and we can't see 'em...  But we can still smell 'em at close range...
                                                                self.script.script_temp_f = 225.0;
                                                                // 15 foot radius...
                                                            }
                                                            // But is it within the specified radius?
                                                            if e < self.script.script_temp_f {
                                                                // Shorten the distance depending on max hits of opponent
                                                                e /= (self.mem[arg_address + 80] as u16 as i32 + 1)
                                                                    as f32;

                                                                // Is it our best distance yet?
                                                                if e < self.script.script_temp_e {
                                                                    // Looks like we've got a new best character...
                                                                    self.script.script_temp_i = i;
                                                                    self.script.script_temp_e = e;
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
                            i += 1;
                        }
                        int_stack.push(self.script.script_temp_i); // Return the best character we found...
                    }
                    OPCODE_FINDPATH => {
                        // Modify gotoxy to be better...
                        // Make sure we're dealin' with a character...
                        let mut m: i32 = 0; // return code...
                        if self.script.current_object_data >= character_ptr(0)
                            && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                        {
                            m = self.room_findpath(
                                self.common.roombuffer,
                                self.script.current_object_data,
                                self.script.current_object_data + 12,
                                self.script.current_object_data + 12,
                                self.script.current_object_data,
                            ) as i32;
                        }
                        int_stack.push(m);
                    }
                    OPCODE_BUTTONPRESS => {
                        let k = int_stack.pop(); // axis (or time)
                        let j = int_stack.pop(); // button
                        i = int_stack.pop(); // code...
                                             // Make sure we're dealin' with a character...
                        if self.script.current_object_data >= character_ptr(0)
                            && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                        {
                            self.script.script_temp_i =
                                (self.script.current_object_data - character_ptr(0)) as i32 / CHARACTER_SIZE;
                            self.character_button_function(self.script.script_temp_i as u16, i as u8, j as u8, k as u8);
                        }
                    }
                    OPCODE_AUTOAIM => {
                        let k = int_stack.pop(); // function return type (X, Y, Z, or CRUNCH...  Must do CRUNCH first)
                        let j = int_stack.pop(); // cone angle (0-65535...  16384 is 90'...)
                        i = int_stack.pop(); // aimer's dexterity (dexterity of 0 is completely random angle, dexterity 50 is aimed precisely at a target enemy, dexterity 25 is a 50-50 mix)
                        self.script.script_temp_j = int_stack.pop(); // aimer's team
                        self.script.script_temp_i = int_stack.pop(); // aimer's spin
                        f = float_stack.pop(); // speed z
                        e = float_stack.pop(); // speed xy

                        // Are we crunchin', or just returning values?
                        if k < AUTOAIM_CRUNCH && k > -1 {
                            // Just returning values...
                            if k == AUTOAIM_TARGET {
                                // I hope this works...  Converting a short to a float...
                                // !!!BAD!!!
                                // !!!BAD!!!  Check this...  May need a +0.5 or somethin'...
                                // !!!BAD!!!
                                float_stack.push(self.script.autoaim_target as f32);
                            } else {
                                float_stack.push(self.script.autoaim_velocity_xyz[k as usize]);
                            }
                        } else {
                            // Doin' the big bad crunch...  Or trying anyway...  Make sure we're dealin' with a character first...
                            if self.script.current_object_data >= character_ptr(0)
                                && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                            {
                                self.autoaim_helper(
                                    e,
                                    f,
                                    self.script.script_temp_i as u16,
                                    self.script.script_temp_j as u8,
                                    i as u8,
                                    j as u16,
                                    self.mem[self.script.current_object_data + 175],
                                    k as u8,
                                );
                            } else {
                                // Looks like we've got a particle...  0 for height...
                                self.autoaim_helper(
                                    e,
                                    f,
                                    self.script.script_temp_i as u16,
                                    self.script.script_temp_j as u8,
                                    i as u8,
                                    j as u16,
                                    0,
                                    k as u8,
                                );
                            }
                            float_stack.push(0.0);
                        }
                    }
                    OPCODE_ROOMHEIGHTXY => {
                        f = float_stack.pop(); // y position
                        e = float_stack.pop(); // x position
                        self.script.script_temp_e = self.room_heightmap_height(self.common.roombuffer, e, f);
                        float_stack.push(self.script.script_temp_e);
                    }
                    OPCODE_WINDOWBORDER => {
                        // Draws a window border on the screen...
                        let k = int_stack.pop(); // border flags
                        let j = int_stack.pop(); // h
                        i = int_stack.pop(); // w
                        self.script.script_window_y = float_stack.pop(); // y
                        self.script.script_window_x = float_stack.pop(); // x
                        opcode = int_stack.peek() as u8; // get_nopop_int_stack(opcode)...  // draggable...
                        self.script.script_window_x = self.script.script_window_x * self.script.script_window_scale
                            + self.mem.f32(self.script.current_object_data);
                        self.script.script_window_y = self.script.script_window_y * self.script.script_window_scale
                            + self.mem.f32(self.script.current_object_data + 4);
                        if DEVTOOL {
                            self.render.script_window_w = i as f32 * self.script.script_window_scale;
                            self.render.script_window_h = j as f32 * self.script.script_window_scale;
                        }

                        // Allow the players to drag windows around...  Also check if the cursor is inside the window...
                        if opcode != 0
                            && self.input.mouse_down[BUTTON0] != 0
                            && self.input.mouse_last_object == self.script.current_object_data
                            && self.input.mouse_last_item == DRAG_ITEM
                            && self.input.mouse_last_x > self.script.script_window_x - self.script.script_window_scale
                            && self.input.mouse_last_y > self.script.script_window_y - self.script.script_window_scale
                            && self.input.mouse_last_x
                                < self.script.script_window_x
                                    + self.script.script_window_scale
                                    + i as f32 * self.script.script_window_scale
                            && self.input.mouse_last_y
                                < self.script.script_window_y + j as f32 * self.script.script_window_scale
                        {
                            if DEVTOOL && opcode != BORDER_DRAG {
                                // Modeler tools...
                                if opcode == BORDER_SELECT {
                                    // Selection box thing
                                    if !self.render.selection_box_on {
                                        self.render.selection_box_on = true;
                                        self.render.selection_box_tl[X] = self.input.mouse_x;
                                        self.render.selection_box_tl[Y] = self.input.mouse_y;
                                        self.render.selection_box_min[X] = self.script.script_window_x;
                                        self.render.selection_box_min[Y] = self.script.script_window_y;
                                        self.render.selection_box_max[X] =
                                            self.script.script_window_x + i as f32 * self.script.script_window_scale;
                                        self.render.selection_box_max[Y] =
                                            self.script.script_window_y + j as f32 * self.script.script_window_scale;
                                        if !self.input.key_down[SCANCODE_LSHIFT]
                                            && !self.input.key_down[SCANCODE_RSHIFT]
                                        {
                                            {
                                                self.render.select_num = 0;
                                            }
                                            {
                                                self.room.room_select_num = 0;
                                            }
                                        }
                                    }
                                    self.render.selection_box_br[X] = self.input.mouse_x;
                                    self.render.selection_box_br[Y] = self.input.mouse_y;
                                } else if opcode == BORDER_CROSS_HAIRS {
                                    self.render.selection_close_type = BORDER_CROSS_HAIRS;
                                } else if opcode == BORDER_POINT_PICK {
                                    if !self.render.select_pick_on {
                                        self.render.selection_close_type = BORDER_POINT_PICK;
                                    }
                                    self.render.select_pick_on = true;
                                } else if opcode == BORDER_MOVE {
                                    // Movement or rotation or scaling...
                                    if !self.render.select_move_on {
                                        self.render.selection_close_type = BORDER_CROSS_HAIRS;
                                        self.render.select_move_on = true;
                                        self.render.rotation_view = self.render.selection_view;
                                    } else {
                                        if self.render.rotation_view == self.render.selection_view {
                                            self.render.selection_close_type = BORDER_MOVE;
                                        }
                                    }
                                }
                            } else {
                                // Allow dragging
                                self.mem.set_f32(
                                    self.script.current_object_data,
                                    self.mem.f32(self.script.current_object_data)
                                        + (self.input.mouse_x - self.input.mouse_last_x),
                                );
                                self.mem.set_f32(
                                    self.script.current_object_data + 4,
                                    self.mem.f32(self.script.current_object_data + 4)
                                        + (self.input.mouse_y - self.input.mouse_last_y),
                                );
                                self.script.script_window_x += self.input.mouse_x - self.input.mouse_last_x;
                                self.script.script_window_y += self.input.mouse_y - self.input.mouse_last_y;
                                if DEVTOOL {
                                    self.render.selection_box_on = false;
                                }
                            }
                        }
                        if self.input.mouse_x > self.script.script_window_x - self.script.script_window_scale
                            && self.input.mouse_y > self.script.script_window_y - self.script.script_window_scale
                            && self.input.mouse_x
                                < self.script.script_window_x
                                    + self.script.script_window_scale
                                    + i as f32 * self.script.script_window_scale
                            && self.input.mouse_y
                                < self.script.script_window_y
                                    + self.script.script_window_scale
                                    + j as f32 * self.script.script_window_scale
                        {
                            self.input.mouse_current_object = self.script.current_object_data;
                            self.input.mouse_current_item = NO_ITEM;
                            if self.input.mouse_pressed[BUTTON0]
                                && self.input.mouse_last_object == self.script.current_object_data
                            {
                                {
                                    self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                        ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE) as u16;
                                    self.object.promotion_count += 1;
                                }
                            }
                            if opcode != 0
                                && (self.input.mouse_pressed[BUTTON0] || self.input.mouse_last_item == DRAG_ITEM)
                            {
                                self.input.mouse_current_item = DRAG_ITEM;
                            }
                        }

                        // Draw the window
                        self.display_window(
                            self.script.script_window_x,
                            self.script.script_window_y,
                            i as f32,
                            j as f32,
                            self.script.script_window_scale,
                            k as u16,
                        );
                    }
                    OPCODE_WINDOWSTRING => {
                        // Draws a string within a window border...
                        arg_address = int_stack.pop() as u32; // string
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x
                        i = int_stack.pop(); // color
                        self.mem[COLOR_TEMP] = (i >> 16) as u8;
                        self.mem[COLOR_TEMP + 1] = (i >> 8) as u8;
                        self.mem[COLOR_TEMP + 2] = i as u8;
                        self.display_color(COLOR_TEMP);
                        if i == 0 {
                            // Black text should use the book texture...
                            display_pick_texture(self.display.texture_bookfnt);
                        } else {
                            // Normal text
                            display_pick_texture(self.display.texture_ascii);
                        }
                        e = e * self.script.script_window_scale + self.script.script_window_x;
                        f = f * self.script.script_window_scale + self.script.script_window_y;
                        self.display_string(arg_address, e, f, self.script.script_window_scale);
                        int_stack.push(1);
                    }
                    OPCODE_WINDOWMINILIST => {
                        // Adds a mini list style input within a window border...
                        arg_address = int_stack.pop() as u32; // option string
                        let k = int_stack.pop(); // expansion state
                        let j = int_stack.pop(); // h
                        i = int_stack.pop(); // w
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x

                        let mut m: i32 = 0;
                        opcode = 0;
                        if j > 0 && i > 0 {
                            e = e * self.script.script_window_scale + self.script.script_window_x;
                            f = f * self.script.script_window_scale + self.script.script_window_y;
                            self.display_mini_list(
                                arg_address,
                                e,
                                f,
                                i as u8,
                                j as u8,
                                self.script.script_window_scale,
                                k as u16,
                            );

                            // Input handling...
                            opcode = k as u8; // The expansion information
                            keepgoing = 0; // Count of mice not over item
                            m = k >> 8; // The selected list item...

                            if self.input.mouse_last_object == self.script.current_object_data
                                && self.input.mouse_last_item == self.script.current_object_item
                            {
                                // Able to handle input clicks...
                                if self.input.mouse_pressed[BUTTON0] && opcode < 129 {
                                    opcode = 129;
                                    // Delay window ordering effect until after all windows have been drawn...
                                    {
                                        self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                            ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE)
                                                as u16;
                                        self.object.promotion_count += 1;
                                    }
                                } else {
                                    if opcode > 128 {
                                        // List is expanding
                                        if opcode < 239 {
                                            opcode += 16;
                                        } else {
                                            // List is fully expanded...  Check for selection...
                                            self.script.script_temp_f = f + 1.5 * self.script.script_window_scale;
                                            opcode = 255;
                                            if self.input.mouse_y > self.script.script_temp_f {
                                                opcode = ((self.input.mouse_y - self.script.script_temp_f)
                                                    / self.script.script_window_scale)
                                                    as i32
                                                    as u8;
                                                if (opcode as i32) < j {
                                                    self.script.script_temp_e =
                                                        e + self.script.script_window_scale * i as f32;
                                                    self.script.script_temp_f +=
                                                        self.script.script_window_scale * opcode as f32;
                                                    self.script.script_temp_y =
                                                        self.script.script_temp_f + self.script.script_window_scale;
                                                    self.display_highlight(
                                                        e,
                                                        self.script.script_temp_f,
                                                        self.script.script_temp_e,
                                                        self.script.script_temp_y,
                                                    );
                                                }
                                            }
                                            if self.input.mouse_pressed[BUTTON0]
                                                || self.input.mouse_unpressed[BUTTON0] != 0
                                            {
                                                // Did we pick something?
                                                if (opcode as i32) < j {
                                                    // Remember the selection, and make it shrink again...
                                                    self.input.mouse_current_item = self.script.current_object_item;
                                                    m = opcode as i32;
                                                    opcode = 128;
                                                } else {
                                                    if self.input.mouse_pressed[BUTTON0] {
                                                        // Make it shrink again...
                                                        opcode = 128;
                                                    } else {
                                                        // Unclick doesn't close on main entry...
                                                        opcode = 255;
                                                    }
                                                }
                                            } else {
                                                // Stay expanded
                                                opcode = 255;
                                            }
                                        }
                                    } else {
                                        // Mouse is over button, so make it highlight...
                                        opcode = 128;
                                    }
                                }
                            } else {
                                // Mouse isn't over button, so make it shrink...
                                keepgoing += 1;
                            }

                            // Is it expanded???
                            if opcode > 128 {
                                // Yup...  Need to check even if cursor isn't inside window...
                                if self.input.mouse_x > e
                                    && self.input.mouse_y > f
                                    && self.input.mouse_x < e + i as f32 * self.script.script_window_scale
                                    && self.input.mouse_y < f + (j + 2) as f32 * self.script.script_window_scale
                                {
                                    self.input.mouse_current_object = self.script.current_object_data;
                                    self.input.mouse_current_item = self.script.current_object_item;
                                }
                            } else {
                                // Nope...  Only check if cursor is inside window...
                                if self.input.mouse_current_object == self.script.current_object_data
                                    && self.input.mouse_x > e
                                    && self.input.mouse_y > f
                                    && self.input.mouse_x < e + i as f32 * self.script.script_window_scale
                                    && self.input.mouse_y < f + self.script.script_window_scale
                                {
                                    self.input.mouse_current_item = self.script.current_object_item;
                                }
                            }

                            // Make the button shrink
                            if keepgoing != 0 {
                                if opcode > 128 {
                                    opcode = 128;
                                }
                                opcode -= 4;
                                if opcode > 128 {
                                    opcode = 0;
                                }
                            }
                            keepgoing = 1; // so we don't kill the script...
                        }

                        self.script.current_object_item += 1;
                        m = m << 8 | opcode as i32;
                        int_stack.push(m);
                    }
                    OPCODE_WINDOWSLIDER => {
                        // Adds a slider style input within a window border...
                        let mut k = int_stack.pop(); // dinglethorpe position
                        let j = int_stack.pop(); // h
                        i = int_stack.pop(); // w
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x
                        e = e * self.script.script_window_scale + self.script.script_window_x;
                        f = f * self.script.script_window_scale + self.script.script_window_y;
                        self.display_slider(e, f, i as u8, j as u8, self.script.script_window_scale, k as f32 / 255.0);

                        // Input handling...
                        if i > j {
                            e += 0.5 * self.script.script_window_scale;
                        } else {
                            f += 0.5 * self.script.script_window_scale;
                        }

                        if self.input.mouse_last_item == self.script.current_object_item
                            && self.input.mouse_last_object == self.script.current_object_data
                        {
                            if self.input.mouse_down[BUTTON0] != 0 {
                                self.input.mouse_current_item = self.script.current_object_item;
                                self.input.mouse_current_object = self.script.current_object_data;
                                if i > j {
                                    // Horizontal...
                                    self.script.script_temp_e = (i - 1) as f32 * self.script.script_window_scale;
                                    k = ((self.input.mouse_x - e) / self.script.script_temp_e * 255.0) as i32;
                                    if k < 0 {
                                        k = 0;
                                    }
                                    if k > 255 {
                                        k = 255;
                                    }
                                } else {
                                    // Vertical...
                                    self.script.script_temp_f = (j - 1) as f32 * self.script.script_window_scale;
                                    k = ((self.input.mouse_y - f) / self.script.script_temp_f * 255.0) as i32;
                                    if k < 0 {
                                        k = 0;
                                    }
                                    if k > 255 {
                                        k = 255;
                                    }
                                }
                            } else {
                                self.input.mouse_last_item = NO_ITEM;
                            }
                        } else {
                            // Is the mouse inside the slider?
                            if self.input.mouse_x > e && self.input.mouse_y > f {
                                if i > j {
                                    // Horizontal...
                                    self.script.script_temp_e = e + (i - 1) as f32 * self.script.script_window_scale;
                                    if self.input.mouse_x < self.script.script_temp_e
                                        && self.input.mouse_y < f + self.script.script_window_scale
                                        && self.input.mouse_pressed[BUTTON0]
                                    {
                                        self.input.mouse_current_item = self.script.current_object_item;
                                        self.input.mouse_current_object = self.script.current_object_data;
                                        // Delay window ordering effect until after all windows have been drawn...
                                        {
                                            self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                                ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE)
                                                    as u16;
                                            self.object.promotion_count += 1;
                                        }
                                    }
                                } else {
                                    // Vertical
                                    self.script.script_temp_f = f + (j - 1) as f32 * self.script.script_window_scale;
                                    if self.input.mouse_x < e + self.script.script_window_scale
                                        && self.input.mouse_y < self.script.script_temp_f
                                        && self.input.mouse_pressed[BUTTON0]
                                    {
                                        self.input.mouse_current_item = self.script.current_object_item;
                                        self.input.mouse_current_object = self.script.current_object_data;
                                        // Delay window ordering effect until after all windows have been drawn...
                                        {
                                            self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                                ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE)
                                                    as u16;
                                            self.object.promotion_count += 1;
                                        }
                                    }
                                }
                            }
                        }

                        self.script.current_object_item += 1;
                        int_stack.push(k);
                    }
                    OPCODE_WINDOWIMAGE => {
                        let mut k = int_stack.pop(); // current state
                        arg_address = int_stack.pop() as u32; // alt text string
                        call_address = int_stack.pop() as u32; // image file
                        self.script.script_temp_f = float_stack.pop(); // h
                        self.script.script_temp_e = float_stack.pop(); // w
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x
                        e = e * self.script.script_window_scale + self.script.script_window_x; // Top left x
                        f = f * self.script.script_window_scale + self.script.script_window_y; // Top left y
                        self.script.script_temp_e = self.script.script_window_scale * self.script.script_temp_e + e; // Bottom right x
                        self.script.script_temp_f = self.script.script_window_scale * self.script.script_temp_f + f; // Bottom right y

                        // Draw the image...  Can pass NULL instead of a filename to act as a hotspot...
                        if call_address != NULL {
                            if call_address == 1 {
                                // Kanji image...
                                if arg_address != NULL {
                                    self.display_color(BLACK);
                                } else {
                                    self.display_color(WHITE);
                                }
                                self.display_kanji(
                                    k as u16,
                                    e,
                                    f,
                                    self.script.script_temp_e - e,
                                    self.script.script_temp_f - f,
                                );
                                k = 0;
                                arg_address = NULL;
                            } else {
                                // Normal image...
                                self.display_color(WHITE);
                                call_address += 2;
                                display_image(
                                    e,
                                    f,
                                    self.script.script_temp_e,
                                    self.script.script_temp_f,
                                    self.mem.u32(call_address),
                                );
                            }
                        }

                        // Check mouse over...
                        let mut m: i32 = 0;
                        if self.input.mouse_x > e
                            && self.input.mouse_y > f
                            && self.input.mouse_x < self.script.script_temp_e
                            && self.input.mouse_y < self.script.script_temp_f
                        {
                            self.input.mouse_current_object = self.script.current_object_data;
                            self.input.mouse_current_item = self.script.current_object_item;
                            if self.input.mouse_last_object == self.script.current_object_data
                                && self.input.mouse_last_item == self.script.current_object_item
                            {
                                // Cap the alt text timer at 50...
                                if k < 50 {
                                    k += (self.engine.main_frame_skip as i32) << 1;
                                    if k > 50 {
                                        k = 50;
                                    }
                                }
                                m += 1;

                                // Draw the alternate text...
                                if k >= 50 {
                                    // Allow scripts to use NULL for alt text...
                                    if arg_address != NULL {
                                        // Display it later...  With cursor drawings...
                                        self.mem.strcpy(MOUSE_TEXT, arg_address);
                                    }
                                }

                                // Handle clicks...
                                if self.input.mouse_pressed[BUTTON0] {
                                    k = 255;
                                    // Delay window ordering effect until after all windows have been drawn...
                                    {
                                        self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                            ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE)
                                                as u16;
                                        self.object.promotion_count += 1;
                                    }
                                }
                            }
                        }

                        // Kill alt text timer if there aren't any mice over it...
                        if m == 0 {
                            if k > 250 {
                                k -= 1;
                            } else {
                                k = 0;
                            }
                        }

                        self.script.current_object_item += 1;
                        int_stack.push(k);
                    }
                    OPCODE_WINDOWTRACKER => {
                        // The tracker tool for making .MUS files...
                        opcode = int_stack.pop() as u8; // pan
                        let m = int_stack.pop(); // volume
                        let k = int_stack.pop(); // instrument
                        let j = int_stack.pop(); // seconds to display
                        i = int_stack.pop(); // time offset
                        call_address = int_stack.pop() as u32; // MUS file data
                        self.script.script_temp_f = float_stack.pop(); // h
                        self.script.script_temp_e = float_stack.pop(); // w
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x
                        if DEVTOOL {
                            e = e * self.script.script_window_scale + self.script.script_window_x; // Top left x
                            f = f * self.script.script_window_scale + self.script.script_window_y; // Top left y
                            self.script.script_temp_e = self.script.script_window_scale * self.script.script_temp_e + e; // Bottom right x
                            self.script.script_temp_f = self.script.script_window_scale * self.script.script_temp_f + f; // Bottom right y
                            int_stack.push(self.tool_tracker(
                                e,
                                f,
                                self.script.script_temp_e,
                                self.script.script_temp_f,
                                call_address,
                                i,
                                j,
                                k,
                                m,
                                opcode,
                            ));
                        } else {
                            int_stack.push(0);
                        }
                        self.script.current_object_item += 1;
                    }
                    OPCODE_WINDOWBOOK => {
                        // Draws the top 2/3 pages of a book and the associated text...
                        call_address = int_stack.pop() as u32; // filedata
                        let mut m = int_stack.pop(); // pageturn
                        let k = int_stack.pop(); // number of pages
                        let j = int_stack.pop(); // h (15)
                        i = int_stack.pop(); // w (25)
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x

                        opcode = (m >> 5) as u8; // The current page (must be less than number of pages...  0 if one page... )
                        opcode <<= 1; // Always an even number...  Page to display on right side...
                        m &= 31; // The current frame
                        e = e * self.script.script_window_scale + self.script.script_window_x; // Top left x
                        f = f * self.script.script_window_scale + self.script.script_window_y; // Top left y
                        self.script.script_temp_e = self.script.script_window_scale * 0.75;
                        self.script.script_temp_i = i * j; // Page skip...

                        // Filesize must be w*h*pages
                        // Draw the pages...
                        if m != 0 {
                            // Left page
                            if opcode != 0 && (opcode as i32 - 1) < k {
                                self.display_book_page(
                                    call_address + self.script.script_temp_i as u32 * (opcode as u32 - 1),
                                    e,
                                    f,
                                    PAGE_XY + 6696,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    true,
                                    opcode - 1,
                                );
                            } else {
                                self.display_book_page(
                                    NULL,
                                    e,
                                    f,
                                    PAGE_XY + 6696,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    true,
                                    opcode - 1,
                                );
                            }

                            // Right page
                            if (opcode as i32 + 2) < k {
                                self.display_book_page(
                                    call_address + self.script.script_temp_i as u32 * (opcode as u32 + 2),
                                    e,
                                    f,
                                    PAGE_XY,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    false,
                                    opcode + 2,
                                );
                            } else {
                                self.display_book_page(
                                    NULL,
                                    e,
                                    f,
                                    PAGE_XY,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    false,
                                    opcode + 2,
                                );
                            }

                            // Turning page
                            if (opcode as i32) < k {
                                self.display_book_page(
                                    call_address + self.script.script_temp_i as u32 * opcode as u32,
                                    e,
                                    f,
                                    PAGE_XY + m as u32 * 216,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    false,
                                    opcode,
                                );
                            } else {
                                self.display_book_page(
                                    NULL,
                                    e,
                                    f,
                                    PAGE_XY + m as u32 * 216,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    false,
                                    opcode,
                                );
                            }
                            if (opcode as i32 + 1) < k {
                                self.display_book_page(
                                    call_address + self.script.script_temp_i as u32 * (opcode as u32 + 1),
                                    e,
                                    f,
                                    PAGE_XY + m as u32 * 216,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    true,
                                    opcode + 1,
                                );
                            } else {
                                self.display_book_page(
                                    NULL,
                                    e,
                                    f,
                                    PAGE_XY + m as u32 * 216,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    true,
                                    opcode + 1,
                                );
                            }
                        } else {
                            // Left page
                            if opcode != 0 && (opcode as i32 - 1) < k {
                                self.display_book_page(
                                    call_address + self.script.script_temp_i as u32 * (opcode as u32 - 1),
                                    e,
                                    f,
                                    PAGE_XY + 6696,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    true,
                                    opcode - 1,
                                );
                            } else {
                                self.display_book_page(
                                    NULL,
                                    e,
                                    f,
                                    PAGE_XY + 6696,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    true,
                                    opcode - 1,
                                );
                            }

                            // Right page
                            if (opcode as i32) < k {
                                self.display_book_page(
                                    call_address + self.script.script_temp_i as u32 * opcode as u32,
                                    e,
                                    f,
                                    PAGE_XY,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    false,
                                    opcode,
                                );
                            } else {
                                self.display_book_page(
                                    NULL,
                                    e,
                                    f,
                                    PAGE_XY,
                                    self.script.script_temp_e,
                                    i,
                                    j,
                                    false,
                                    opcode,
                                );
                            }
                        }
                        int_stack.push(1);
                    }
                    OPCODE_WINDOWINPUT => {
                        let k = int_stack.pop(); // next item offset
                        call_address = int_stack.pop() as u32; // string
                        i = int_stack.pop(); // w
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x

                        // Draw the box...
                        e = e * self.script.script_window_scale + self.script.script_window_x; // Top left x
                        f = f * self.script.script_window_scale + self.script.script_window_y; // Top left y

                        // Is this the active input box?
                        if self.input.last_input_object == self.script.current_object_data
                            && self.input.last_input_item == self.script.current_object_item
                        {
                            // Yup...  Draw cursor and check keyboard...
                            self.input.input_active = 3;
                            self.display_input(
                                call_address,
                                e,
                                f,
                                i as i8,
                                self.script.script_window_scale,
                                self.input.last_input_cursor_pos as i8,
                            );
                            if self.input.last_input_cursor_pos >= 0 && self.input.last_input_cursor_pos < i {
                                opcode = self.input_read_key_buffer();
                                if opcode != 0 {
                                    // We have input...
                                    if opcode == 8 || opcode == 127 {
                                        self.input.last_input_cursor_pos -= 1;
                                        if self.input.last_input_cursor_pos < 0 {
                                            self.input.last_input_cursor_pos = 0;
                                        }
                                        self.mem[call_address + self.input.last_input_cursor_pos as u32] = 0;
                                    } else {
                                        if opcode == 13 {
                                            // Enter key...
                                            self.input.last_input_cursor_pos = 255;
                                            self.input.last_input_item += k as u16;
                                            // Offset to next item
                                        } else if self.input.last_input_cursor_pos < i - 1 {
                                            // Some other key...
                                            self.mem[call_address + self.input.last_input_cursor_pos as u32] = opcode;
                                            self.input.last_input_cursor_pos += 1;
                                            self.mem[call_address + self.input.last_input_cursor_pos as u32] = 0;
                                        }
                                    }
                                }
                            }
                            int_stack.push(self.input.last_input_cursor_pos);
                            if self.input.last_input_cursor_pos == 255 {
                                self.input.last_input_cursor_pos = 0;
                            }
                        } else {
                            // Nope... Don't draw cursor
                            self.display_input(call_address, e, f, i as i8, self.script.script_window_scale, -1);
                            int_stack.push(-1);
                        }

                        // Check input handling...
                        self.script.script_temp_e = e + i as f32 * self.script.script_window_scale;
                        self.script.script_temp_f = f + self.script.script_window_scale;

                        if self.input.mouse_x > e
                            && self.input.mouse_y > f
                            && self.input.mouse_x < self.script.script_temp_e
                            && self.input.mouse_y < self.script.script_temp_f
                        {
                            self.input.mouse_current_object = self.script.current_object_data;
                            self.input.mouse_current_item = self.script.current_object_item;
                            if (self.input.mouse_pressed[BUTTON0] || self.input.mouse_pressed[1])
                                && self.input.mouse_last_object == self.script.current_object_data
                                && self.input.mouse_last_item == self.script.current_object_item
                            {
                                // Only allow one input box to take from the keyboard...
                                self.input.last_input_object = self.script.current_object_data;
                                self.input.last_input_item = self.script.current_object_item;
                                {
                                    self.input.key_buffer_read = 0;
                                    self.input.key_buffer_write = 0;
                                }
                                if self.input.mouse_pressed[BUTTON0] {
                                    // Keep the current string...
                                    self.input.last_input_cursor_pos = self.mem.strlen(call_address);
                                } else {
                                    // Kill the current string...
                                    self.mem[call_address] = 0;
                                    self.input.last_input_cursor_pos = 0;
                                }

                                // Delay window ordering effect until after all windows have been drawn...
                                {
                                    self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                        ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE) as u16;
                                    self.object.promotion_count += 1;
                                }
                            }
                        }

                        self.script.current_object_item += 1;
                    }
                    OPCODE_WINDOWEMACS => {
                        if DEVTOOL {
                            call_address = int_stack.pop() as u32; // file
                            let mut m = int_stack.pop(); // cursorx,cursory,scrolldown
                            let mut k = int_stack.pop(); // h
                            i = int_stack.pop(); // w
                            f = float_stack.pop(); // y
                            e = float_stack.pop(); // x

                            // Draw the text editor...
                            e = e * self.script.script_window_scale + self.script.script_window_x; // Top left x
                            f = f * self.script.script_window_scale + self.script.script_window_y; // Top left y
                            self.display_emacs(
                                e,
                                f,
                                i,
                                k,
                                m as u8 & 63,
                                (m >> 6) as u8 & 63,
                                (m >> 12) as u8,
                                (m >> 20) as u16 & 4095,
                                call_address,
                                self.script.script_window_scale,
                            );

                            // Handle cursor clicks
                            self.script.script_temp_e = e + self.script.script_window_scale * i as f32;
                            self.script.script_temp_f = f + self.script.script_window_scale * k as f32;
                            self.script.script_temp_i = (i >> 1) + i;
                            self.script.script_temp_k = (k >> 1) + k;
                            let mut j = m & 63; // curx
                            k = m >> 6 & 63; // cury

                            if self.input.mouse_x > e
                                && self.input.mouse_y > f
                                && self.input.mouse_x < self.script.script_temp_e
                                && self.input.mouse_y < self.script.script_temp_f
                            {
                                self.input.mouse_current_object = self.script.current_object_data;
                                self.input.mouse_current_item = self.script.current_object_item;
                                if self.input.mouse_pressed[BUTTON0]
                                    && self.input.mouse_last_object == self.script.current_object_data
                                    && self.input.mouse_last_item == self.script.current_object_item
                                {
                                    // Only allow one input box to take from the keyboard...
                                    self.input.last_input_object = self.script.current_object_data;
                                    self.input.last_input_item = self.script.current_object_item;
                                    {
                                        self.input.key_buffer_read = 0;
                                        self.input.key_buffer_write = 0;
                                    }
                                    self.input.last_input_cursor_pos = 0;

                                    // Figure out the new cursor location...
                                    j = ((self.input.mouse_x - e) / (self.script.script_temp_e - e)
                                        * self.script.script_temp_i as f32)
                                        as i32;
                                    k = ((self.input.mouse_y - f) / (self.script.script_temp_f - f)
                                        * self.script.script_temp_k as f32)
                                        as i32;

                                    // Delay window ordering effect until after all windows have been drawn...
                                    {
                                        self.object.promotion_buffer[(self.object.promotion_count & 15) as usize] =
                                            ((self.script.current_object_data - window_ptr(0)) as i32 / WINDOW_SIZE)
                                                as u16;
                                        self.object.promotion_count += 1;
                                    }
                                }
                            }
                            i = m >> 12 & 255; // xscroll
                            m = m >> 20 & 4095; // yscroll

                            // Handle typematic input
                            if self.input.last_input_object == self.script.current_object_data
                                && self.input.last_input_item == self.script.current_object_item
                            {
                                // Emacs is active...  Check cursor movement
                                self.input.input_active = 3;
                                if self.input.key_pressed[SCANCODE_UP] || self.input.key_pressed[SCANCODE_KP_8] {
                                    if k > 4 {
                                        k -= 1;
                                    } else if m > 0 {
                                        m -= 1;
                                    } else if k > 0 {
                                        k -= 1;
                                    }
                                    self.script.emacs_buffer_write = 0;
                                }
                                if self.input.key_pressed[SCANCODE_DOWN] || self.input.key_pressed[SCANCODE_KP_2] {
                                    if k < self.script.script_temp_k - 4 {
                                        k += 1;
                                    } else {
                                        if m < 4095 {
                                            m += 1;
                                        } else if k < self.script.script_temp_k {
                                            k += 1;
                                        }
                                    }
                                    self.script.emacs_buffer_write = 0;
                                }
                                if self.input.key_pressed[SCANCODE_LEFT] || self.input.key_pressed[SCANCODE_KP_4] {
                                    if j > 4 {
                                        j -= 1;
                                    } else if i > 0 {
                                        i -= 1;
                                    } else if j > 0 {
                                        j -= 1;
                                    }
                                    self.script.emacs_buffer_write = 0;
                                }
                                if self.input.key_pressed[SCANCODE_RIGHT] || self.input.key_pressed[SCANCODE_KP_6] {
                                    if j < self.script.script_temp_i - 4 {
                                        j += 1;
                                    } else if i < 255 {
                                        i += 1;
                                    } else if j < self.script.script_temp_i {
                                        j += 1;
                                    }
                                    self.script.emacs_buffer_write = 0;
                                }
                                if self.input.key_pressed[SCANCODE_HOME] {
                                    j = 0;
                                    i = 0;
                                    self.script.emacs_buffer_write = 0;
                                }
                                if self.input.key_pressed[SCANCODE_PAGEUP] {
                                    m -= self.script.script_temp_k - 4;
                                    if m < 0 {
                                        k = 0;
                                        m = 0;
                                    }
                                    self.script.emacs_buffer_write = 0;
                                }
                                if self.input.key_pressed[SCANCODE_PAGEDOWN] {
                                    m += self.script.script_temp_k - 4;
                                    if m > 4095 {
                                        m = 4095;
                                    }
                                    self.script.emacs_buffer_write = 0;
                                }

                                // Figure out the current cursor position in the data
                                self.mem[COLOR_TEMP] = self.script.script_temp_k as u8;
                                self.script.script_temp_k = m + k;
                                opcode = k as u8;
                                k = 0;
                                self.script.script_temp_j = 1;
                                while self.script.script_temp_k > 0 && k < TEXT_SIZE {
                                    self.script.script_temp_j = self.mem.strlen(call_address) + 1;
                                    k += self.script.script_temp_j;
                                    call_address += self.script.script_temp_j as u32;
                                    self.script.script_temp_k -= 1;
                                }
                                k = opcode as i32;
                                self.script.script_temp_k = self.mem.strlen(call_address);
                                opcode = 0;
                                if j + i > self.script.script_temp_k {
                                    // Cursor is past end of text...
                                    opcode = j as u8 + i as u8 - self.script.script_temp_k as u8;
                                    call_address += self.script.script_temp_k as u32;
                                } else {
                                    call_address += j as u32 + i as u32;
                                }

                                // End key...  More difficult cursor movement...
                                if self.input.key_pressed[SCANCODE_END] {
                                    if opcode != 0 {
                                        j += i;
                                        j -= opcode as i32;
                                    } else {
                                        j += i;
                                        j += self.mem.strlen(call_address);
                                    }
                                    i = 0;
                                    if j > self.script.script_temp_i - 4 {
                                        i = j - (self.script.script_temp_i - 4);
                                        j = self.script.script_temp_i - 4;
                                    }
                                    self.script.emacs_buffer_write = 0;
                                }

                                // Check normal key presses and insert/delete data...
                                self.script.script_temp_k = self.input_read_key_buffer() as i32;
                                if self.script.script_temp_k != 0 {
                                    // We have input...
                                    'sw17: {
                                        match self.script.script_temp_k {
                                            8 => {
                                                self.script.emacs_buffer_write = 0;
                                                if i == 0 && j == 0 {
                                                    // Go to end of last line...
                                                    j += self.script.script_temp_j - 1;
                                                    if j > self.script.script_temp_i - 4 {
                                                        i = j - (self.script.script_temp_i - 4);
                                                        j = self.script.script_temp_i - 4;
                                                    }

                                                    // Move the cursor...
                                                    if k > 4 {
                                                        k -= 1;
                                                        call_address -= 1;
                                                    } else if m > 0 {
                                                        m -= 1;
                                                        call_address -= 1;
                                                    } else if k > 0 {
                                                        k -= 1;
                                                        call_address -= 1;
                                                    } else {
                                                        break 'sw17; // No data to left
                                                    }
                                                } else {
                                                    // Move the cursor
                                                    if j > 4 {
                                                        j -= 1;
                                                        call_address -= 1;
                                                    } else if i > 0 {
                                                        i -= 1;
                                                        call_address -= 1;
                                                    } else {
                                                        j -= 1;
                                                        call_address -= 1;
                                                    }
                                                }
                                                // (falls through)
                                                // Delete the text
                                                self.script.emacs_buffer_write = 0;
                                                if opcode == 0 {
                                                    self.sdf_insert_data(call_address, NULL, -1);
                                                }
                                            }
                                            // Fall through to delete...
                                            127 => {
                                                // Delete the text
                                                self.script.emacs_buffer_write = 0;
                                                if opcode == 0 {
                                                    self.sdf_insert_data(call_address, NULL, -1);
                                                }
                                            }
                                            13 => {
                                                self.script.emacs_buffer_write = 0;
                                                self.script.script_temp_k = self.mem[COLOR_TEMP] as i32;
                                                self.mem[COLOR_TEMP] = 0;
                                                self.sdf_insert_data(call_address, COLOR_TEMP, 1);
                                                j = 0;
                                                i = 0;
                                                if k < self.script.script_temp_k - 4 {
                                                    k += 1;
                                                } else if m < 2047 {
                                                    m += 1;
                                                } else if k < self.script.script_temp_k {
                                                    k += 1;
                                                }
                                            }
                                            _ => {
                                                if (self.input.key_down[SCANCODE_RCTRL]
                                                    || self.input.key_down[SCANCODE_LCTRL])
                                                    && (self.script.script_temp_k == b'x' as i32
                                                        || self.script.script_temp_k == b'k' as i32
                                                        || self.script.script_temp_k == b'c' as i32
                                                        || self.script.script_temp_k == b'v' as i32
                                                        || self.script.script_temp_k == b'h' as i32
                                                        || self.script.script_temp_k == b'b' as i32)
                                                {
                                                    if self.script.script_temp_k == b'v' as i32 {
                                                        self.emacs_paste(call_address);
                                                        self.script.emacs_buffer_write = 0;
                                                        while self.script.emacs_buffer_write
                                                            < self.script.emacs_return_count
                                                        {
                                                            if k < self.mem[COLOR_TEMP] as i32 - 4 {
                                                                k += 1;
                                                            } else if m < 2047 {
                                                                m += 1;
                                                            } else if k < self.mem[COLOR_TEMP] as i32 {
                                                                k += 1;
                                                            }
                                                            self.script.emacs_buffer_write += 1;
                                                        }
                                                        self.script.emacs_buffer_write = 0;
                                                    } else if self.script.script_temp_k == b'c' as i32 {
                                                        self.emacs_copy(call_address);
                                                    } else if self.script.script_temp_k == b'b' as i32
                                                        || self.script.script_temp_k == b'h' as i32
                                                    {
                                                        if k < self.mem[COLOR_TEMP] as i32 - 4 {
                                                            k += 1;
                                                        } else if m < 2047 {
                                                            m += 1;
                                                        } else if k < self.mem[COLOR_TEMP] as i32 {
                                                            k += 1;
                                                        }
                                                        self.script.emacs_buffer_write = 0;
                                                        self.mem[COLOR_TEMP] = b' ';
                                                        while opcode > 0 {
                                                            self.sdf_insert_data(call_address, COLOR_TEMP, 1);
                                                            call_address += 1;
                                                            opcode -= 1;
                                                        }
                                                        if self.script.script_temp_k == b'b' as i32 {
                                                            self.sdf_insert_data(
                                                                call_address,
                                                                EMACS_BAD,
                                                                EMACS_BAD_SIZE,
                                                            );
                                                        } else {
                                                            self.sdf_insert_data(
                                                                call_address,
                                                                EMACS_HORIZ,
                                                                EMACS_HORIZ_SIZE,
                                                            );
                                                        }
                                                    } else {
                                                        self.emacs_copy(call_address);
                                                        self.emacs_delete(call_address);
                                                    }
                                                } else {
                                                    self.script.emacs_buffer_write = 0;
                                                    self.mem[COLOR_TEMP] = b' ';
                                                    while opcode > 0 {
                                                        self.sdf_insert_data(call_address, COLOR_TEMP, 1);
                                                        call_address += 1;
                                                        opcode -= 1;
                                                    }
                                                    self.mem[COLOR_TEMP] = self.script.script_temp_k as u8;
                                                    self.sdf_insert_data(call_address, COLOR_TEMP, 1);
                                                    if j < self.script.script_temp_i - 4 {
                                                        j += 1;
                                                    } else if i < 255 {
                                                        i += 1;
                                                    } else if j < self.script.script_temp_i {
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                // Emacs is not active...
                                j = 63;
                                k = 63;
                            }
                            self.script.current_object_item += 1;

                            // Throw back the new cursor data
                            j &= 63;
                            j |= (k & 63) << 6;
                            j |= (i & 255) << 12;
                            j = j as u32 as i32 | ((m as u32 & 4095) as i32) << 20;
                            int_stack.push(j);
                        }
                    }
                    OPCODE_WINDOWMEGAIMAGE => {
                        // Draw a deformable, blendable, colorable image...
                        call_address = int_stack.pop() as u32; // Image file
                        let k = int_stack.pop(); // Alpha + Blend mode
                        i = int_stack.pop(); // Color

                        // Texture coordinates
                        f = float_stack.pop(); // ty
                        e = float_stack.pop(); // tx
                        self.script.script_texpoint[2][Y] = f; // t2y
                        self.script.script_texpoint[2][X] = e; // t2x
                        self.script.script_texpoint[3][Y] = f; // t3y
                        self.script.script_texpoint[1][X] = e; // t1x
                        f = float_stack.pop(); // ty
                        e = float_stack.pop(); // tx
                        self.script.script_texpoint[0][Y] = f; // t0y
                        self.script.script_texpoint[0][X] = e; // t0x
                        self.script.script_texpoint[1][Y] = f; // t1y
                        self.script.script_texpoint[3][X] = e; // t3x

                        // Shape coordinates
                        f = float_stack.pop(); // p3y
                        e = float_stack.pop(); // p3x
                        self.script.script_point[3][Y] =
                            f * self.script.script_window_scale + self.script.script_window_y;
                        self.script.script_point[3][X] =
                            e * self.script.script_window_scale + self.script.script_window_x;
                        f = float_stack.pop(); // p3y
                        e = float_stack.pop(); // p3x
                        self.script.script_point[2][Y] =
                            f * self.script.script_window_scale + self.script.script_window_y;
                        self.script.script_point[2][X] =
                            e * self.script.script_window_scale + self.script.script_window_x;
                        f = float_stack.pop(); // p3y
                        e = float_stack.pop(); // p3x
                        self.script.script_point[1][Y] =
                            f * self.script.script_window_scale + self.script.script_window_y;
                        self.script.script_point[1][X] =
                            e * self.script.script_window_scale + self.script.script_window_x;
                        f = float_stack.pop(); // p3y
                        e = float_stack.pop(); // p3x
                        self.script.script_point[0][Y] =
                            f * self.script.script_window_scale + self.script.script_window_y;
                        self.script.script_point[0][X] =
                            e * self.script.script_window_scale + self.script.script_window_x;

                        self.mem[COLOR_TEMP] = (i >> 16) as u8;
                        self.mem[COLOR_TEMP + 1] = (i >> 8) as u8;
                        self.mem[COLOR_TEMP + 2] = i as u8;
                        if k != 0 {
                            self.mem[COLOR_TEMP + 3] = k as u8;
                            self.display_color_alpha(COLOR_TEMP);
                            if k & ALPHA_LIGHT != 0 {
                                display_blend_light();
                            }
                        } else {
                            self.display_color(COLOR_TEMP);
                        }
                        if call_address == NULL {
                            display_texture_off();
                            // Draw the image
                            display_start_fan();
                            display_vertex_xy(self.script.script_point[0][X], self.script.script_point[0][Y]);
                            display_vertex_xy(self.script.script_point[1][X], self.script.script_point[1][Y]);
                            display_vertex_xy(self.script.script_point[2][X], self.script.script_point[2][Y]);
                            display_vertex_xy(self.script.script_point[3][X], self.script.script_point[3][Y]);
                            display_end();
                            display_texture_on();
                        } else {
                            call_address += 2;
                            display_pick_texture(self.mem.u32(call_address));
                            // Draw the image
                            display_start_fan();
                            display_texpos_xy(self.script.script_texpoint[0][X], self.script.script_texpoint[0][Y]);
                            display_vertex_xy(self.script.script_point[0][X], self.script.script_point[0][Y]);
                            display_texpos_xy(self.script.script_texpoint[1][X], self.script.script_texpoint[1][Y]);
                            display_vertex_xy(self.script.script_point[1][X], self.script.script_point[1][Y]);
                            display_texpos_xy(self.script.script_texpoint[2][X], self.script.script_texpoint[2][Y]);
                            display_vertex_xy(self.script.script_point[2][X], self.script.script_point[2][Y]);
                            display_texpos_xy(self.script.script_texpoint[3][X], self.script.script_texpoint[3][Y]);
                            display_vertex_xy(self.script.script_point[3][X], self.script.script_point[3][Y]);
                            display_end();
                        }
                        if k & ALPHA_LIGHT != 0 {
                            display_blend_trans();
                        }
                        int_stack.push(1);
                    }
                    OPCODE_WINDOW3DSTART => {
                        int_stack.pop(); // Detail level override  !!!BAD!!!  Unused...
                        self.script.script_temp_f = float_stack.pop(); // H
                        self.script.script_temp_e = float_stack.pop(); // W
                        f = float_stack.pop(); // Y
                        e = float_stack.pop(); // X

                        e = e * self.script.script_window_scale + self.script.script_window_x; // Top left x (0 - 400)
                        f = f * self.script.script_window_scale + self.script.script_window_y; // Top left y (0 - 300)
                        self.script.script_temp_e *= self.script.script_window_scale; // W (0 - 400)
                        self.script.script_temp_f *= self.script.script_window_scale; // H (0 - 300)

                        // Setup default lighting...
                        self.render.global_render_light_color_rgb[0] = 255;
                        self.render.global_render_light_color_rgb[1] = 255;
                        self.render.global_render_light_color_rgb[2] = 255;
                        self.render.global_render_light_offset_xy[X] = 0.75; // 0.25f;
                        self.render.global_render_light_offset_xy[Y] = 0.60; // 0.38f;

                        // Remember the position of the new viewport...
                        self.script.window3d_x = e;
                        self.script.window3d_y = f;
                        self.script.window3d_w = self.script.script_temp_e;
                        self.script.window3d_h = self.script.script_temp_f;

                        // 400x300 notation to true screen coordinates
                        self.script.return_float = self.display.screen_x as f32 / self.display.virtual_x;
                        e *= self.script.return_float;
                        self.script.script_temp_e *= self.script.return_float;
                        self.script.return_float = self.display.screen_y as f32 / self.display.virtual_y;
                        f *= self.script.return_float;
                        self.script.script_temp_f *= self.script.return_float;

                        // GL Likes lower left corner...  Cartesian coordinates
                        f = self.display.screen_y as f32 - f - self.script.script_temp_f;

                        // Set viewport
                        display_viewport(
                            e as i32,
                            f as i32,
                            self.script.script_temp_e as i32,
                            self.script.script_temp_f as i32,
                        );
                        display_zbuffer_on();

                        // Make depth work...
                        e = self.script.window3d_order as f32 * (0.5 / MAX_WINDOW as f32);
                        display_depth_overlay(e);
                        int_stack.push(1);
                    }
                    OPCODE_WINDOW3DEND => {
                        self.gl_load_matrix(WINDOW_CAMERA_MATRIX);
                        display_viewport(0, 0, self.display.screen_x, self.display.screen_y);
                        display_zbuffer_off();
                        display_depth_scene();
                        display_blend_trans();
                        int_stack.push(1);
                    }
                    OPCODE_WINDOW3DPOSITION => {
                        opcode = int_stack.pop() as u8; // Position type
                        self.script.script_temp_e = float_stack.pop(); // Z
                        f = float_stack.pop(); // Y
                        e = float_stack.pop(); // X
                        if opcode == WIN_CAMERA {
                            self.mem.set_f32(WINDOW3D_CAMERA_XYZ, e);
                            self.mem.set_f32(WINDOW3D_CAMERA_XYZ + 4, f);
                            self.mem.set_f32(WINDOW3D_CAMERA_XYZ + 8, self.script.script_temp_e);
                            self.display_look_at(WINDOW3D_CAMERA_XYZ, WINDOW3D_TARGET_XYZ);
                        } else if opcode == WIN_TARGET {
                            self.mem.set_f32(WINDOW3D_TARGET_XYZ, e);
                            self.mem.set_f32(WINDOW3D_TARGET_XYZ + 4, f);
                            self.mem.set_f32(WINDOW3D_TARGET_XYZ + 8, self.script.script_temp_e);
                        } else if opcode == WIN_LIGHT {
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                        } else if opcode == WIN_ORTHO {
                            // Special for modeler...
                            gl::matrix_mode(gl::PROJECTION);
                            gl::load_identity();
                            gl::ortho(
                                -(e as f64),
                                e as f64,
                                -(f as f64),
                                f as f64,
                                ZNEAR as f64,
                                self.script.script_temp_e as f64,
                            );
                            gl::matrix_mode(gl::MODELVIEW);
                        } else if opcode == WIN_FRUSTUM {
                            // Special for modeler...
                            gl::matrix_mode(gl::PROJECTION);
                            gl::load_identity();
                            gl::frustum(
                                -(e as f64),
                                e as f64,
                                -(f as f64),
                                f as f64,
                                ZNEAR as f64,
                                self.script.script_temp_e as f64,
                            );
                            self.display.screen_frustum_x = e;
                            self.display.screen_frustum_y = f;
                            gl::matrix_mode(gl::MODELVIEW);
                        } else if DEVTOOL {
                            // Special for modeler...
                            gl::scalef(e, f, self.script.script_temp_e);
                        }
                        int_stack.push(1);
                    }
                    OPCODE_WINDOW3DMODEL => {
                        let k = int_stack.pop(); // Main alpha
                        let j = int_stack.pop(); // Current frame
                        i = int_stack.pop(); // Character model data block offset...  First entry is RDY filestart...
                        call_address = self.script.current_object_data + i as u32; // Actual position of model data block...
                        opcode = int_stack.pop() as u8; // Mode
                        {
                            let rdy_ptr = self.model_slot_get_ptr(call_address);
                            if rdy_ptr == NULL {
                                break 'sw1;
                            }
                            self.model_slot_resolve_textures(call_address, tex_block);
                            match opcode & 240 {
                                WIN_3D_SHADOW => {
                                    display_blend_trans();
                                    display_cull_off();
                                    self.render_rdy_shadow(rdy_ptr, j as u16, 0.0, 0.0, 0.0, opcode);
                                    display_cull_on();
                                }
                                WIN_3D_MODEL => {
                                    // Figure out the matrix to use...
                                    if i == MODEL_BASE_FILE {
                                        // Clear the base matrix...
                                        {
                                            self.mem.set_f32(SCRIPT_MATRIX, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 4, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 8, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 12, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 16, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 20, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 24, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 28, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 32, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 36, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 40, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 44, 0.0);
                                        }
                                        self.render_generate_model_world_data(
                                            rdy_ptr,
                                            j as u16,
                                            SCRIPT_MATRIX,
                                            self.common.mainbuffer,
                                        ); // Generate new bone frame in mainbuffer
                                        self.render_rdy(
                                            rdy_ptr,
                                            j as u16,
                                            opcode,
                                            tex_block,
                                            k as u8,
                                            self.common.mainbuffer,
                                            false,
                                            0,
                                        );
                                    } else if i == MODEL_RIDER_FILE {
                                        // Set the base matrix to attach to the saddle bone...
                                        {
                                            self.mem.set_f32(SCRIPT_MATRIX, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 4, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 8, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 12, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 16, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 20, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 24, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 28, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 32, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 36, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 40, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 44, 0.0);
                                        }
                                        self.script_matrix_from_bone(SADDLE_BONE as u8); // Uses data in mainbuffer from last base...
                                        self.render_generate_model_world_data(
                                            rdy_ptr,
                                            j as u16,
                                            SCRIPT_MATRIX,
                                            self.common.mainbuffer,
                                        ); // Generate new bone frame in mainbuffer
                                        self.render_rdy(
                                            rdy_ptr,
                                            j as u16,
                                            opcode,
                                            tex_block,
                                            k as u8,
                                            self.common.mainbuffer,
                                            false,
                                            0,
                                        );
                                    } else if i >= MODEL_LEFT_FILE {
                                        // Use a temporary matrix to attach to the desired weapon bone...
                                        {
                                            self.mem.set_f32(SCRIPT_MATRIX, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 4, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 8, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 12, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 16, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 20, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 24, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 28, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 32, 1.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 36, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 40, 0.0);
                                            self.mem.set_f32(SCRIPT_MATRIX + 44, 0.0);
                                        }
                                        self.script_matrix_from_bone(1 + ((i - MODEL_LEFT_FILE) / 24) as u8); // Uses data in mainbuffer from last base...
                                        self.render_generate_model_world_data(
                                            rdy_ptr,
                                            j as u16,
                                            SCRIPT_MATRIX,
                                            self.common.subbuffer,
                                        ); // Generate new bone frame in subbuffer
                                        i = self.render.global_num_bone as i32;
                                        arg_address = self.render.global_bone_data;
                                        self.render_rdy(
                                            rdy_ptr,
                                            j as u16,
                                            opcode,
                                            tex_block,
                                            k as u8,
                                            self.common.subbuffer,
                                            false,
                                            0,
                                        );
                                        self.render.global_bone_data = arg_address;
                                        self.render.global_num_bone = i as u16;
                                    } else {
                                        // Overlaps base bones...
                                        self.render_rdy(
                                            rdy_ptr,
                                            j as u16,
                                            opcode,
                                            tex_block,
                                            k as u8,
                                            self.common.mainbuffer,
                                            false,
                                            0,
                                        );
                                    }
                                }
                                WIN_3D_AXIS => {
                                    display_texture_off();
                                    self.render_axis();
                                    self.render_bounding_box();
                                    display_texture_on();
                                }
                                WIN_3D_BONE => {
                                    self.render_rdy(rdy_ptr, j as u16, opcode, tex_block, k as u8, NULL, false, 0);
                                }
                                WIN_3D_VERTEX => {
                                    self.render_rdy(rdy_ptr, j as u16, opcode, tex_block, k as u8, NULL, false, 0);
                                }
                                WIN_3D_BONE_UPDATE => {
                                    self.render_rdy(rdy_ptr, j as u16, opcode, tex_block, k as u8, NULL, false, 0);
                                }
                                WIN_3D_TEXVERTEX => {
                                    self.render_rdy(rdy_ptr, j as u16, opcode, tex_block, k as u8, NULL, false, 0);
                                }
                                WIN_3D_SKIN_FROM_CAMERA => {
                                    self.render_rdy(rdy_ptr, j as u16, opcode, tex_block, k as u8, NULL, false, 0);
                                }
                                WIN_3D_MODEL_EDIT => {
                                    {
                                        self.mem.set_f32(SCRIPT_MATRIX, 1.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 4, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 8, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 12, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 16, 1.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 20, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 24, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 28, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 32, 1.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 36, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 40, 0.0);
                                        self.mem.set_f32(SCRIPT_MATRIX + 44, 0.0);
                                    }
                                    self.render_generate_model_world_data(
                                        rdy_ptr,
                                        j as u16,
                                        SCRIPT_MATRIX,
                                        self.common.mainbuffer,
                                    ); // Generate new bone frame in mainbuffer (so others attach correctly)
                                    self.render_rdy(
                                        rdy_ptr,
                                        j as u16,
                                        WIN_3D_MODEL,
                                        tex_block,
                                        k as u8,
                                        NULL,
                                        false,
                                        0,
                                    );
                                }
                                _ => {}
                            }
                        }
                        int_stack.push(1);
                    }
                    OPCODE_MODELASSIGN => {
                        // Set the color and textures for a given character or window...
                        let j = int_stack.pop(); // Color or Texture filestart
                        i = int_stack.pop(); // Location to stick the color or texture...
                        {
                            let slot_ptr = j as u32;
                            if slot_ptr != NULL && self.sdf_find_index_by_data(slot_ptr) != 65535 {
                                self.model_slot_set_ptr(i as u32, slot_ptr);
                            } else {
                                // Color or other non-pointer value — store raw
                                self.mem.set_u32(i as u32, j as u32);
                            }
                        }
                    }
                    OPCODE_PARTICLEBOUNCE => {
                        // Reflects a particle off collision_normal_xyz, changing its velocities...
                        // !!!BAD!!!
                        // !!!BAD!!!  Should probably axe this...
                        // !!!BAD!!!
                        int_stack.push(1);
                    }
                    OPCODE_WINDOWEDITKANJI => {
                        // Scripted vector font tool...
                        let j = int_stack.pop(); // Font to edit
                        self.script.script_temp_f = float_stack.pop(); // Scale
                        f = float_stack.pop(); // y
                        e = float_stack.pop(); // x
                        i = int_stack.pop(); // Edit mode
                        if DEVTOOL {
                            self.script.script_temp_f *= self.script.script_window_scale;
                            e = e * self.script.script_window_scale + self.script.script_window_x; // Top left x
                            f = f * self.script.script_window_scale + self.script.script_window_y; // Top left y
                            self.tool_kanjiedit(j as u16, e, f, self.script.script_temp_f, i as u16);
                        }
                    }
                    OPCODE_WINDOW3DROOM => {
                        let k = int_stack.pop(); // The ROOM_MODE_??? thing
                        let j = int_stack.pop(); // The rotation (0-65535)
                        i = int_stack.pop(); // The RGB color
                        call_address = int_stack.pop() as u32; // The start of the SRF file...
                        self.script.script_temp_e = float_stack.pop(); // z center position
                        f = float_stack.pop(); // y center position
                        e = float_stack.pop(); // x center position

                        self.mem[COLOR_TEMP] = (i >> 16) as u8; // Red
                        self.mem[COLOR_TEMP + 1] = (i >> 8) as u8; // Green
                        self.mem[COLOR_TEMP + 2] = i as u8; // Blue
                        self.mem[COLOR_TEMP + 3] = 255; // Alpha
                        if k == ROOM_MODE_MINIMAP as i32 {
                            display_texture_off();
                        }
                        self.room_draw_srf(
                            e,
                            f,
                            self.script.script_temp_e,
                            call_address,
                            COLOR_TEMP,
                            j as u16,
                            k as u8,
                        );
                        if k == ROOM_MODE_MINIMAP as i32 {
                            display_texture_on();
                        }
                    }
                    OPCODE_INDEXISLOCALPLAYER => {
                        // Return TRUE if argument is one of the player characters
                        let j = int_stack.pop(); // Character index
                        i = 0;
                        if j < MAX_CHARACTER as i32 {
                            let mut k: i32 = 0;
                            while k < MAX_LOCAL_PLAYER {
                                if self.input.player_device_type[k as usize] != 0
                                    && self.mem.u16(LOCAL_PLAYER_CHARACTER + k as u32 * 2) == j as u16
                                {
                                    i = 1;
                                    k = MAX_LOCAL_PLAYER;
                                }
                                k += 1;
                            }
                        }
                        int_stack.push(i);
                    }
                    OPCODE_FINDBINDING => {
                        i = self.mem.u16(self.script.current_object_data + 220) as i32;
                        if i < MAX_CHARACTER as i32 {
                            if self.object.main_character_on[i as usize] != 0 {
                                i = character_ptr(i as u32) as i32;
                            } else {
                                i = 0;
                            }
                        } else {
                            i = 0;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_FINDTARGET => {
                        i = self.mem.u16(self.script.current_object_data + 62) as i32;
                        if i < MAX_CHARACTER as i32 {
                            if self.object.main_character_on[i as usize] != 0 {
                                i = character_ptr(i as u32) as i32;
                            } else {
                                i = 0;
                            }
                        } else {
                            i = 0;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_FINDOWNER => {
                        i = self.mem.u16(self.script.current_object_data + 76) as i32;
                        if i < MAX_CHARACTER as i32 {
                            if self.object.main_character_on[i as usize] != 0 {
                                i = character_ptr(i as u32) as i32;
                            } else {
                                i = 0;
                            }
                        } else {
                            i = 0;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_FINDINDEX => {
                        // Returns 0-MAX_CHARACTER, given a pointer to character data...
                        // Returns 0-MAX_PARTICLE, given a pointer to particle data...
                        // Returns 65535 if bad...
                        call_address = int_stack.pop() as u32;
                        i = 65535;
                        if call_address >= character_ptr(0) && call_address <= character_ptr(MAX_CHARACTER as u32 - 1) {
                            i = (call_address - character_ptr(0)) as i32 / CHARACTER_SIZE;
                            i &= MAX_CHARACTER as i32 - 1;
                        } else if call_address >= particle_ptr(0)
                            && call_address <= particle_ptr(MAX_PARTICLE as u32 - 1)
                        {
                            i = (call_address - particle_ptr(0)) as i32 / PARTICLE_SIZE;
                            i &= MAX_PARTICLE as i32 - 1;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_FINDBYINDEX => {
                        // Returns a pointer to a character, given the character's index number
                        i = int_stack.pop();
                        if i < MAX_CHARACTER as i32 {
                            if self.object.main_character_on[i as usize] != 0 {
                                i = character_ptr(i as u32) as i32;
                            } else {
                                i = 0;
                            }
                        } else {
                            i = 0;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_FINDWINDOW => {
                        // Returns a pointer to a window's data, given either (or both) the window's binding character index,
                        // or the window's script data start...  Returns first match, or NULL if none was found...
                        call_address = int_stack.pop() as u32; // Window script data start...
                        let k = int_stack.pop(); // Window's binding character index...

                        i = 0;
                        self.script.script_temp_i = 0;
                        while self.script.script_temp_i < self.object.main_used_window_count as i32 {
                            let j = self.object.main_window_order[self.script.script_temp_i as usize] as i32;
                            if (call_address == self.object.main_window_script_start[j as usize]
                                || call_address == NULL)
                                && (k == self.mem.u16(window_ptr(j as u32) + 220) as i32 || k >= MAX_CHARACTER as i32)
                            {
                                i = window_ptr(j as u32) as i32;
                                self.script.script_temp_i = self.object.main_used_window_count as i32;
                            }
                            self.script.script_temp_i += 1;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_FINDPARTICLE => {
                        // Returns a pointer to a particle, given the particle's index number
                        i = int_stack.pop();
                        if i < MAX_PARTICLE as i32 {
                            if self.object.main_particle_on[i as usize] != 0 {
                                i = particle_ptr(i as u32) as i32;
                            } else {
                                i = 0;
                            }
                        } else {
                            i = 0;
                        }
                        int_stack.push(i);
                    }
                    OPCODE_ATTACHTOTARGET => {
                        // Attaches a particle to its target (for stickin' arrows in characters...)
                        // If m is TRUE, the particle attaches to the best non-standard bone of the
                        // character (for stickin' attack particles to a weapon)
                        let m = int_stack.pop(); // The bone type to attach to (0 for standard bones, 1 or 2 for left/right weapons, 255 for special attach-to-vertex thing...)

                        i = 0;
                        if self.script.current_object_data >= particle_ptr(0)
                            && self.script.current_object_data <= particle_ptr(MAX_PARTICLE as u32 - 1)
                        {
                            let j = self.mem.u16(self.script.current_object_data + 62) as i32;
                            if j < MAX_CHARACTER as i32 {
                                let mut k = (self.script.current_object_data - particle_ptr(0)) as i32 / PARTICLE_SIZE;
                                k &= MAX_PARTICLE as i32 - 1; // Should give particle...
                                i = self.particle_attach_to_character(k as u16, j as u16, m as u8) as i32;
                            }
                        }
                        int_stack.push(i);
                    }
                    OPCODE_GETDIRECTION => {
                        // Returns the direction from a character to an XY spot...  Returns 0 - 3,
                        // For Front, Back, Left, Right...
                        f = float_stack.pop(); // Y
                        e = float_stack.pop(); // X

                        // Make sure we're dealin' with a character...
                        i = 0;
                        if self.script.current_object_data >= character_ptr(0)
                            && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                        {
                            // XY Vector to spot...
                            e -= self.mem.f32(self.script.current_object_data);
                            f -= self.mem.f32(self.script.current_object_data + 4);

                            // Dot vector with front and side normals...
                            self.script.script_temp_e = e * self.mem.f32(self.script.current_object_data + 120)
                                + f * self.mem.f32(self.script.current_object_data + 124); // Front dot...
                            self.script.script_temp_f = e * self.mem.f32(self.script.current_object_data + 108)
                                + f * self.mem.f32(self.script.current_object_data + 112); // Side dot...
                            e = self.script.script_temp_e;
                            f = self.script.script_temp_f;
                            e = e.abs();
                            f = f.abs();
                            if e > f {
                                // Forward or backwards...
                                i = if self.script.script_temp_e > 0.0 { DIRECTION_FRONT } else { DIRECTION_BACK };
                            } else {
                                // Left or right...
                                i = if self.script.script_temp_f > 0.0 { DIRECTION_LEFT } else { DIRECTION_RIGHT };
                            }
                        }

                        int_stack.push(i);
                    }
                    OPCODE_DAMAGETARGET => {
                        // Does some damage to the target character...
                        let k = int_stack.pop(); // wound_amount
                        let j = int_stack.pop(); // damage_amount
                        i = int_stack.pop(); // damage_type

                        opcode = self.mem[self.script.current_object_data + 78]; // The team...
                        let m = self.mem.u16(self.script.current_object_data + 62) as i32; // The target
                        if m < MAX_CHARACTER as i32 && self.object.main_character_on[m as u16 as usize] != 0 {
                            // Looks like target is valid...  Find out who the attacker is...
                            self.damage.global_attacker = MAX_CHARACTER;
                            self.damage.global_attack_spin = self.mem.u16(character_ptr(m as u16 as u32) + 56) + 32768;
                            self.script.script_temp_i = 1;
                            if self.script.current_object_data >= particle_ptr(0)
                                && self.script.current_object_data <= particle_ptr(MAX_PARTICLE as u32 - 1)
                            {
                                // Thing doin' damage is a particle...
                                self.damage.global_attacker = self.mem.u16(self.script.current_object_data + 76); // particle's owner is doing attack...
                                if self.mem.u16(self.script.current_object_data + 60) & PART_ATTACK_SPIN_ON != 0 {
                                    // Set global attack spin from particle's location instead of owner's...
                                    self.script.script_temp_i = 0;
                                }
                            } else if self.script.current_object_data >= character_ptr(0)
                                && self.script.current_object_data <= character_ptr(MAX_CHARACTER as u32 - 1)
                            {
                                // Thing doin' damage is a character...
                                self.damage.global_attacker =
                                    ((self.script.current_object_data - character_ptr(0)) as i32 / CHARACTER_SIZE)
                                        as u16
                                        & (MAX_CHARACTER - 1); // character is doing attack...
                                if self.damage.global_attacker as i32 == m {
                                    // Character is hurting itself...  We'll allow that as non-friendly fire...
                                    if opcode == TEAM_GOOD {
                                        opcode = TEAM_MONSTER;
                                    } else {
                                        opcode = TEAM_GOOD;
                                    }
                                }
                            }
                            if self.damage.global_attacker < MAX_CHARACTER {
                                if self.object.main_character_on[self.damage.global_attacker as usize] != 0 {
                                    if self.script.script_temp_i != 0 {
                                        // Direction from attacker's position relative to target...
                                        e = self.mem.f32(character_ptr(m as u16 as u32))
                                            - self.mem.f32(character_ptr(self.damage.global_attacker as u32));
                                        f = self.mem.f32(character_ptr(m as u16 as u32) + 4)
                                            - self.mem.f32(character_ptr(self.damage.global_attacker as u32) + 4);
                                    } else {
                                        // Direction from particle's position relative to target...
                                        e = self.mem.f32(character_ptr(m as u16 as u32))
                                            - self.mem.f32(self.script.current_object_data);
                                        f = self.mem.f32(character_ptr(m as u16 as u32) + 4)
                                            - self.mem.f32(self.script.current_object_data + 4);
                                    }
                                    self.damage.global_attack_spin =
                                        (atan2(f, e) * (65535.0 / (2.0 * PI))) as i32 as i16 as u16;
                                } else {
                                    self.damage.global_attacker = MAX_CHARACTER;
                                }
                            } else {
                                self.damage.global_attacker = MAX_CHARACTER;
                            }
                            self.damage_character(m as u16, i as u8, j as u16, k as u16, opcode);
                        }
                    }
                    OPCODE_EXPERIENCEFUNCTION => {
                        // Gives some experience to a character...
                        let mut k = int_stack.pop(); // affect entire team
                        let j = int_stack.pop(); // experience_amount
                        i = int_stack.pop(); // experience_type
                        let m = int_stack.pop(); // target of function (character index number)
                        if k != 0 {
                            // Give experience to all of target's enemies (characters on different team than target)...
                            if (m as u16) < MAX_CHARACTER && self.object.main_character_on[m as usize] != 0 {
                                k = self.mem[character_ptr(m as u32) + 78] as i32; // k is now target's team...
                                for m in 0..MAX_CHARACTER as i32 {
                                    if self.object.main_character_on[m as usize] != 0
                                        && self.mem[character_ptr(m as u32) + 78] != k as u8
                                    {
                                        // Character is active and on different team than target...
                                        self.experience_function_character(m as u16, i as u8, j as i16, false);
                                    }
                                }
                            }
                            i = 0;
                        } else {
                            // Give experience to just target...
                            i = self.experience_function_character(m as u16, i as u8, j as i16, true) as i32;
                        }
                        int_stack.push(i);
                    }
                    _ => {
                        // If it got here, the opcode is an operand value of some type...
                        // Figure out what type and push it to the appropriate stack...
                        match opcode & 224 {
                            128 => {
                                // It's an integer variable
                                int_stack.push(int_variable[(opcode & (MAX_VARIABLE - 1)) as usize]);
                            }
                            160 => {
                                // It's a property...  Get our memory address from the variable...
                                arg_address = int_variable[(opcode & (MAX_VARIABLE - 1)) as usize] as u32;

                                // Then get the property number from the extension...
                                opcode = self.mem[address];
                                address += 1;

                                // Offset the arg_address to the correct memory location...
                                arg_address += self.object.property_offset[opcode as usize] as u32;
                                match self.object.property_type[opcode as usize] {
                                    VAR_INT => {
                                        // Push the integer value at arg_address...
                                        int_stack.push(self.mem.i32(arg_address));
                                    }
                                    b'P' => {
                                        // 64-bit: read file data pointer from model_slot (file_num+1)
                                        int_stack.push(self.model_slot_get_ptr(arg_address) as i32);
                                    }
                                    VAR_FLOAT => {
                                        // Push the float value at arg_address...
                                        float_stack.push(self.mem.f32(arg_address));
                                    }
                                    VAR_BYTE => {
                                        // Push the byte value at arg_address...
                                        int_stack.push(self.mem[arg_address] as i32);
                                    }
                                    VAR_WORD => {
                                        // Push the word value at arg_address...
                                        int_stack.push(self.mem.u16(arg_address) as i32);
                                    }
                                    _ => {
                                        // Strings and text are put on stack as a pointer...  Can be used with FileWriteByte...
                                        int_stack.push(arg_address as i32);
                                    }
                                }
                            }
                            192 => {
                                // It's a float variable
                                float_stack.push(float_variable[(opcode & (MAX_VARIABLE - 1)) as usize]);
                            }
                            224 => {
                                // It's an extended opcode...
                                match opcode & 31 {
                                    0 => {
                                        // Integer 0
                                        int_stack.push(0);
                                    }
                                    1 => {
                                        // Integer 1
                                        int_stack.push(1);
                                    }
                                    2 => {
                                        // Float 1.0
                                        float_stack.push(1.0);
                                    }
                                    3 => {
                                        // Integer token, 1 byte signed
                                        i = self.mem.i8(address) as i32;
                                        address += 1;
                                        int_stack.push(i);
                                    }
                                    4 => {
                                        // Integer token, 2 byte signed
                                        i = self.sdf_read_unsigned_short(address) as i16 as i32;
                                        address += 2;
                                        int_stack.push(i);
                                    }
                                    5 => {
                                        // Integer token, 4 byte signed
                                        i = self.sdf_read_unsigned_int(address) as i32;
                                        address += 4;
                                        int_stack.push(i);
                                    }
                                    6 => {
                                        // Float token, 4 byte IEEE
                                        f = self.sdf_read_float(address);
                                        address += 4;
                                        float_stack.push(f);
                                    }
                                    7 => {}
                                    8 => {
                                        // File-relative pointer offset, 4 bytes
                                        {
                                            let ptr_off = self.sdf_read_unsigned_int(address);
                                            address += 4;
                                            int_stack.push(if ptr_off != 0 {
                                                (file_start + ptr_off) as i32
                                            } else {
                                                0
                                            });
                                        }
                                    }
                                    9 => {
                                        // File data reference by SDF file number, 4 bytes
                                        {
                                            let file_num = self.sdf_read_unsigned_int(address);
                                            address += 4;
                                            int_stack.push(if file_num < 65535 {
                                                self.sdf_get_file_data(file_num as i32) as i32
                                            } else {
                                                0
                                            });
                                        }
                                    }
                                    _ => {
                                        // Invalid opcode
                                        log!("ERROR:  Invalid extended at 0x{:04x}", opcode as u32);
                                    }
                                }
                            }
                            _ => {
                                // Invalid opcode
                                log!(
                                    "ERROR:  Invalid opcode 0x{:02x} at 0x{:04x}",
                                    opcode as u32,
                                    address - file_start
                                );
                            }
                        }
                    }
                }
            }
        }

        // Return TRUE if return_int is set, FALSE if return_float is set
        self.mem.leave(stack);
        return_int_is_set
    }
}

/// Operands of a running script.  The head wraps around, like the original byte sized index.
struct Stack<T> {
    values: [T; 256],
    head: u8,
}

impl<T: Copy + Default + std::fmt::Display> Stack<T> {
    fn new() -> Self {
        Stack { values: [T::default(); 256], head: 0 }
    }

    fn push(&mut self, value: T) {
        self.values[self.head as usize] = value;
        self.head += 1;
    }

    fn pop(&mut self) -> T {
        self.head -= 1;
        self.values[self.head as usize]
    }

    fn peek(&self) -> T {
        self.values[(self.head - 1) as usize]
    }

    /// Replaces the top value.
    fn apply(&mut self, f: impl FnOnce(T) -> T) {
        let top = (self.head - 1) as usize;
        self.values[top] = f(self.values[top]);
    }

    /// Removes the top values.  They can still be read with [`Stack::above`].
    fn drop(&mut self, count: u8) {
        self.head -= count;
    }

    /// A value that's past the top.
    fn above(&self, offset: u8) -> T {
        self.values[(self.head + offset) as usize]
    }
}
