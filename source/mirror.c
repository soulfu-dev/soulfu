//    SoulFu - 3D Rogue-like dungeon crawler
//    Copyright (C) 2007 Aaron Bishop
//
//    This program is free software: you can redistribute it and/or modify
//    it under the terms of the GNU General Public License as published by
//    the Free Software Foundation, either version 3 of the License, or
//    (at your option) any later version.
//
//    This program is distributed in the hope that it will be useful,
//    but WITHOUT ANY WARRANTY; without even the implied warranty of
//    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//    GNU General Public License for more details.
//
//    You should have received a copy of the GNU General Public License
//    along with this program.  If not, see <http://www.gnu.org/licenses/>.
//
//    web:   http://www.aaronbishopgames.com
//    email: aaron@aaronbishopgames.com

// <ZZ> This file shows the host's game on the clients of a network game (see network.c).  The
//      host's computer moves everything; a client's doesn't run any character or particle
//      scripts, it only draws what it is told.
//
//      Rooms: when the host is in another room, or a client joins, the client gets a
//      NETWORK_MSG_ROOM: which files the room is made of and how it is turned, enough to
//      build the same room (room_uncompress) without anything in it.  Rooms are numbered from
//      1 as the host loads them; 0 says that the host isn't playing right now.
//
//      Before each room comes a NETWORK_MSG_MAP with all of the rooms, for the map window.
//
//      Snapshots: every MIRROR_INTERVAL game updates the host sends each client a
//      NETWORK_MSG_SNAPSHOT: everyone's characters, the characters and particles in the room
//      (packed into words here, only the changed ones sent: netsnap.c), the water level, the
//      screen shake and the sounds since the last one.  Clients say with their input which
//      snapshot they have.
//
//      A client draws the game MIRROR_DELAY updates in the past, so that it nearly always has
//      a snapshot from before and one from after that moment, and moves things smoothly from
//      one to the other.  When snapshots stop coming, everything stands still.  The host's game
//      runs slower than ours would if its computer is slow, so we follow its speed (clock_host).
//
//      Files: script addresses of files differ between computers, so files are sent as a hash
//      of their name and type (everyone has the same datafile.sdf).

#include "soulfu.h"
#include "netsnap.h"

#define MIRROR_INTERVAL     2       // Game updates between snapshots (62.5 updates a second)
#define MIRROR_DELAY        5.0     // How far in the past a client draws, in game updates
#define MIRROR_MAX_FRAME    16      // Snapshots a client remembers
#define MIRROR_MAX_SOUND    32      // Sounds in one snapshot
#define MIRROR_MAX_MESSAGE  400000
#define MIRROR_JUMP         8.0f    // A character that moved more than this between snapshots was put there
#define MIRROR_PART_JUMP    40.0f   // Particles are faster

#define POSITION_SCALE      128.0f  // Positions: s16, so up to 256 feet from the middle of the room
#define MATRIX_SCALE        4096.0f // Matrices: s16, so scaled by up to 8
#define FLOAT_AT(data, offset)  (*((float*) ((data)+(offset))))
#define SHORT_AT(data, offset)  (*((unsigned short*) ((data)+(offset))))


//-----------------------------------------------------------------------------------------------
// How characters and particles are packed into words.  Word 0 is netsnap.c's.  Values are in
// the low half of a word, then the high half.
//-----------------------------------------------------------------------------------------------
#define CHAR_XY             1
#define CHAR_Z_FLOOR        2
#define CHAR_MATRIX         3       // 9 values in 5 words
#define CHAR_SPIN_FRAME     8
#define CHAR_EYE_MOUTH      9       // Frames
#define CHAR_POISON_PETRIFY 10      // Timers, up to TIMER_LIMIT
#define CHAR_DAMAGE         11      // Timer, up to TIMER_LIMIT
#define CHAR_FLAGS_MOUNT    12
#define CHAR_RIDER_OWNER    13
#define CHAR_SCRIPT         14      // File
#define CHAR_BYTES          15      // See char_byte
#define CHAR_NUM_BYTES      24
#define CHAR_MODEL          (CHAR_BYTES + CHAR_NUM_BYTES)   // 15 slots of a model, 4 textures and a color
#define CHAR_NUM_MODEL      90
#define CHAR_NUM_WORD       (CHAR_MODEL + CHAR_NUM_MODEL)
#define TIMER_LIMIT         64      // They count down every update, but look the same above this

#define NONE 65535
static const unsigned short char_byte[CHAR_NUM_BYTES][4] =      // Offsets in the character's data
{
    { 65,  66,  64,  79},           // Action, default action, mount bone, alpha
    { 78, 104, 105,  96},           // Team, more, virtue and other flags
    {175, 206, 204, 190},           // Height, brightness, class, keys
    { 80,  81,  82,  83},           // Hits
    { 84,  85,  86,  87},           // Mana, strength, dexterity
    { 88,  89,  90,  91},           // Intelligence, virtues
    { 92,  93,  94,  95},
    { 97,  98,  99, 100},           // Defenses
    {101, 102, 103, 216},           // Enchantments
    { 70,  71,  73,  74},           // Experience, level, stat points
    {188, 189, 217,  75},           // Money, mana cost, combo
    {180, 181, 205, 248},           // Food, script flags, legs
    {144, 145, 146, 147},           // Name
    {148, 149, 150, 151},
    {152, 153, 154, 155},
    {156, 157, 158, 159},
    {160, 161, 162, 163},           // Box size
    {224, 225, 226, 227},           // Items
    {228, 229, 230, 231},
    {232, 233, 234, 235},
    {236, 237, 238, 239},
    {240, 241, 242, 243},           // Equipment
    {244, 245, 246, 247},
    { 48,  NONE, NONE, NONE},       // Flatness
};
#define BYTES_ACTION (CHAR_BYTES + 0)

#define PART_XY             1
#define PART_Z_LAST_Z       2
#define PART_LAST_XY        3
#define PART_LENGTH         4       // Float
#define PART_WIDTH          5       // Float
#define PART_IMAGE          6       // File
#define PART_COLOR          7       // Red, green, blue, number
#define PART_SPIN_FLAGS     8
#define PART_ALPHA_STUCK    9       // Alpha, bone, who it's stuck to (u16)
#define PART_BONE_OFFSET    10      // Where on the bone: 6 bytes in 2 words
#define PART_NUM_WORD       12


//-----------------------------------------------------------------------------------------------
// Files
//-----------------------------------------------------------------------------------------------
#define FILE_TABLE_SIZE     16384   // More than twice as many as there can be files
typedef struct
{
    unsigned int id;                // 0 if unused
    int address;                    // Script address of the data
    unsigned char* data;
    unsigned char type;             // SDF_FILE_IS_*
} MIRROR_FILE;
static MIRROR_FILE file_by_id[FILE_TABLE_SIZE];
static MIRROR_FILE file_by_address[FILE_TABLE_SIZE];
static unsigned char file_table_ready = FALSE;

static unsigned int file_address_slot(int address)
{
    return (((unsigned int) address) >> 16) & (FILE_TABLE_SIZE-1);    // Files start 64K apart
}

static void file_table_setup(void)
{
    // <ZZ> Lists all of the files by name and by address...
    MIRROR_FILE entry;
    unsigned char* index;
    unsigned int slot;
    int i, j, clashes = 0;

    memset(file_by_id, 0, sizeof(file_by_id));
    memset(file_by_address, 0, sizeof(file_by_address));
    repeat(i, sdf_num_files)
    {
        index = sdf_index + (i<<4);
        entry.type = index[4] & 15;
        entry.data = sdf_get_file_data(i);
        if(entry.type != SDF_FILE_IS_RUN && entry.type != SDF_FILE_IS_RGB && entry.type != SDF_FILE_IS_RDY &&
           entry.type != SDF_FILE_IS_RAW && entry.type != SDF_FILE_IS_SRF && entry.type != SDF_FILE_IS_MUS &&
           entry.type != SDF_FILE_IS_DDD) continue;
        if(entry.data == NULL) continue;
        entry.address = smem_addr(entry.data);
        entry.id = 2166136261u ^ entry.type;                    // FNV-1a
        entry.id *= 16777619u;
        for(j = 8; j < 16 && index[j]; j++)
        {
            entry.id = (entry.id ^ index[j]) * 16777619u;
        }
        if(entry.id == 0) entry.id = 1;

        slot = entry.id & (FILE_TABLE_SIZE-1);
        while(file_by_id[slot].id && file_by_id[slot].id != entry.id) slot = (slot+1) & (FILE_TABLE_SIZE-1);
        if(file_by_id[slot].id)
        {
            clashes++;                                          // The first one is found by name too
            continue;
        }
        file_by_id[slot] = entry;
        slot = file_address_slot(entry.address);
        while(file_by_address[slot].id) slot = (slot+1) & (FILE_TABLE_SIZE-1);
        file_by_address[slot] = entry;
    }
    if(clashes > 0) log_message("INFO:   %d files can't be told apart in a network game", clashes);
    file_table_ready = TRUE;
}

unsigned int mirror_file_id_at(int address)
{
    // <ZZ> Returns what to call the file at a script address, 0 if there is none...
    unsigned int slot;
    if(address <= 0) return 0;
    if(!file_table_ready) file_table_setup();
    slot = file_address_slot(address);
    while(file_by_address[slot].id)
    {
        if(file_by_address[slot].address == address) return file_by_address[slot].id;
        slot = (slot+1) & (FILE_TABLE_SIZE-1);
    }
    return 0;
}

unsigned int mirror_file_id(unsigned char* data)
{
    return data ? mirror_file_id_at(smem_addr(data)) : 0;
}

static MIRROR_FILE* file_find(unsigned int id, unsigned char type)
{
    // <ZZ> Returns the file with an id, or NULL if there is none of that type...
    unsigned int slot = id & (FILE_TABLE_SIZE-1);
    if(id == 0) return NULL;
    if(!file_table_ready) file_table_setup();
    while(file_by_id[slot].id)
    {
        if(file_by_id[slot].id == id)
        {
            return (file_by_id[slot].type == type) ? &file_by_id[slot] : NULL;
        }
        slot = (slot+1) & (FILE_TABLE_SIZE-1);
    }
    return NULL;
}

unsigned char* mirror_file_find(unsigned int id, unsigned char type)
{
    MIRROR_FILE* file = file_find(id, type);
    return file ? file->data : NULL;
}

int mirror_file_address(unsigned int id, unsigned char type)
{
    MIRROR_FILE* file = file_find(id, type);
    return file ? file->address : 0;
}


//-----------------------------------------------------------------------------------------------
// Reading and writing messages (little endian)
//-----------------------------------------------------------------------------------------------
typedef struct
{
    const unsigned char* read;
    const unsigned char* end;
    unsigned char bad;              // Read past the end
} MIRROR_READER;

static unsigned char* put_number(unsigned char* write, unsigned int value, int bytes)
{
    while(bytes > 0)
    {
        *write++ = (unsigned char) value;
        value >>= 8;
        bytes--;
    }
    return write;
}

static unsigned int get_number(MIRROR_READER* reader, int bytes)
{
    unsigned int value = 0;
    int i;
    if(reader->end - reader->read < bytes)
    {
        reader->bad = TRUE;
        reader->read = reader->end;
        return 0;
    }
    repeat(i, bytes)
    {
        value |= ((unsigned int) *reader->read++) << (i*8);
    }
    return value;
}

static unsigned int pack_value(float value, float scale)
{
    value *= scale;
    value += (value < 0.0f) ? -0.5f : 0.5f;
    if(!(value > -32767.0f)) value = -32767.0f;                 // NaN too
    if(value > 32767.0f) value = 32767.0f;
    return (unsigned int) (unsigned short) (signed short) value;
}

static unsigned int pack_two(float low, float high, float scale)
{
    return pack_value(low, scale) | (pack_value(high, scale) << 16);
}

static float unpack_low(unsigned int word, float scale)     { return ((signed short) (word & 65535)) / scale; }
static float unpack_high(unsigned int word, float scale)    { return ((signed short) (word >> 16)) / scale; }


//-----------------------------------------------------------------------------------------------
// The host's side: what the game told us
//-----------------------------------------------------------------------------------------------
static unsigned char* room_srf = NULL;          // The room we're in
static unsigned char* room_ddd = NULL;
static int room_map_room = -1;
static unsigned char* room_texture[32];
static unsigned char room_number = 0;           // Never 0 once a room was loaded
static unsigned short room_turn = 0;            // How far the camera turned with the last change
static unsigned short camera_turn = 0;          // How far it turned since the last frame
static unsigned char* water_texture[3][MAX_WATER_FRAME];
static unsigned char* music_file = NULL;
static unsigned short music_start = 0;
static unsigned char music_play_mode = MUSIC_STOP;
static unsigned int music_number = 1;           // Goes up with every song

typedef struct
{
    unsigned int file;                          // Id
    unsigned char volume;
    unsigned short pitch;
    unsigned int xy, z;                         // Packed
} MIRROR_SOUND;
static MIRROR_SOUND host_sound[MIRROR_MAX_SOUND];
static int host_num_sound = 0;

static NETSNAP_SOURCE host_character;
static NETSNAP_SOURCE host_particle;
static unsigned char host_character_spawned[MAX_CHARACTER];     // To see which slots were given to something else
static unsigned char host_particle_spawned[MAX_PARTICLE];
static unsigned int host_snapshot = 0;
static unsigned int host_last_frame = 0;
static unsigned char host_ready = FALSE;        // There are clients, and the tables above are set up
static unsigned int client_confirmed[NET_MAX_PEERS];
static int client_room[NET_MAX_PEERS];          // The room message it got last, -1 for none
static unsigned int client_music[NET_MAX_PEERS];

static unsigned char mirror_buffer[MIRROR_MAX_MESSAGE];

void mirror_room_loaded(unsigned char* srf_file, unsigned char* ddd_file, int map_room)
{
    // <ZZ> The game loaded a room...  Its textures come next.
    room_srf = srf_file;
    room_ddd = ddd_file;
    room_map_room = (map_room >= 0 && map_room < num_map_room) ? map_room : -1;
    memset(room_texture, 0, sizeof(room_texture));
    room_number++;
    if(room_number == 0) room_number = 1;
    room_turn = camera_turn;
}

void mirror_room_texture(int texture, unsigned char* rgb_file)
{
    room_texture[texture & 31] = rgb_file;
}

void mirror_water_texture(int which, int frame, unsigned char* rgb_file)
{
    if(which >= 0 && which < 3 && frame >= 0 && frame < MAX_WATER_FRAME) water_texture[which][frame] = rgb_file;
}

void mirror_camera_turned(unsigned short turn)
{
    // <ZZ> A script turned the camera, usually to go with a new room...
    camera_turn += turn;
}

void mirror_sound(unsigned char* sound_file, int volume, unsigned short pitch_skip, float* xyz)
{
    // <ZZ> Something in the room made a sound...
    MIRROR_SOUND* sound;
    if(!host_ready || host_num_sound >= MIRROR_MAX_SOUND || volume <= 0) return;
    sound = &host_sound[host_num_sound];
    sound->file = mirror_file_id(sound_file);
    sound->volume = (unsigned char) ((volume > 255) ? 255 : volume);
    sound->pitch = pitch_skip;
    sound->xy = pack_two(xyz[X], xyz[Y], POSITION_SCALE);
    sound->z = pack_value(xyz[Z], POSITION_SCALE);
    if(sound->file) host_num_sound++;
}

void mirror_music(unsigned char* file, unsigned short start_time, unsigned char mode)
{
    music_file = file;
    music_start = start_time;
    music_play_mode = mode;
    music_number++;
}


//-----------------------------------------------------------------------------------------------
// The host's side: sending it
//-----------------------------------------------------------------------------------------------
static void pack_character(int character, unsigned int* word)
{
    // <ZZ> Packs what clients need of a character...
    unsigned char* data = main_character_data[character];
    unsigned int value;
    int i, j;

    memset(word, 0, CHAR_NUM_WORD * sizeof(unsigned int));
    if(SHORT_AT(data, 164) >= MAX_CHARACTER)
    {
        // Riders sit where their mount's saddle is...
        word[CHAR_XY] = pack_two(FLOAT_AT(data, 0), FLOAT_AT(data, 4), POSITION_SCALE);
        repeat(i, 9)
        {
            word[CHAR_MATRIX + (i>>1)] |= pack_value(FLOAT_AT(data, 108 + (i<<2)), MATRIX_SCALE) << ((i&1)<<4);
        }
        word[CHAR_SPIN_FRAME] = SHORT_AT(data, 56);
        word[CHAR_Z_FLOOR] = pack_value(FLOAT_AT(data, 8), POSITION_SCALE);
    }
    word[CHAR_Z_FLOOR] |= pack_value(FLOAT_AT(data, 44), POSITION_SCALE) << 16;
    word[CHAR_SPIN_FRAME] |= SHORT_AT(data, 178) << 16;
    word[CHAR_EYE_MOUTH] = SHORT_AT(data, 182) | (SHORT_AT(data, 184) << 16);
    word[CHAR_POISON_PETRIFY] = ((SHORT_AT(data, 40) > TIMER_LIMIT) ? TIMER_LIMIT : SHORT_AT(data, 40)) |
                                (((SHORT_AT(data, 42) > TIMER_LIMIT) ? TIMER_LIMIT : SHORT_AT(data, 42)) << 16);
    word[CHAR_DAMAGE] = (SHORT_AT(data, 168) > TIMER_LIMIT) ? TIMER_LIMIT : SHORT_AT(data, 168);
    word[CHAR_FLAGS_MOUNT] = SHORT_AT(data, 60) | ((unsigned int) SHORT_AT(data, 164) << 16);
    word[CHAR_RIDER_OWNER] = SHORT_AT(data, 106) | ((unsigned int) SHORT_AT(data, 76) << 16);
    word[CHAR_SCRIPT] = mirror_file_id(main_character_script_start[character]);
    repeat(i, CHAR_NUM_BYTES)
    {
        repeat(j, 4)
        {
            if(char_byte[i][j] != NONE) word[CHAR_BYTES+i] |= ((unsigned int) data[char_byte[i][j]]) << (j*8);
        }
    }
    repeat(i, CHAR_NUM_MODEL)
    {
        memcpy(&value, data + 256 + (i<<2), 4);
        word[CHAR_MODEL+i] = ((i % 6) == 5) ? value : mirror_file_id_at((int) value);
    }
}

static void pack_particle(int particle, unsigned int* word)
{
    // <ZZ> Packs what clients need of a particle...
    unsigned char* data = main_particle_data[particle];
    int address;

    memset(word, 0, PART_NUM_WORD * sizeof(unsigned int));
    memcpy(&word[PART_LENGTH], data+36, 4);
    memcpy(&word[PART_WIDTH], data+40, 4);
    memcpy(&address, data+44, 4);
    memcpy(&word[PART_COLOR], data+48, 4);
    word[PART_IMAGE] = mirror_file_id_at(address);
    word[PART_SPIN_FLAGS] = SHORT_AT(data, 56) | ((unsigned int) SHORT_AT(data, 60) << 16);
    word[PART_ALPHA_STUCK] = data[79];
    if(SHORT_AT(data, 60) & PART_STUCK_ON)
    {
        // Clients find out where it is from the character's bones...
        word[PART_ALPHA_STUCK] |= (data[64] << 8) | ((unsigned int) SHORT_AT(data, 86) << 16);
        memcpy(&word[PART_BONE_OFFSET], data+68, 6);
    }
    else
    {
        word[PART_XY] = pack_two(FLOAT_AT(data, 0), FLOAT_AT(data, 4), POSITION_SCALE);
        word[PART_Z_LAST_Z] = pack_two(FLOAT_AT(data, 8), FLOAT_AT(data, 20), POSITION_SCALE);
        word[PART_LAST_XY] = pack_two(FLOAT_AT(data, 12), FLOAT_AT(data, 16), POSITION_SCALE);
    }
}

static void host_take_snapshot(void)
{
    // <ZZ> Remembers how everything in the room is right now...
    unsigned int word[CHAR_NUM_WORD];
    int i;

    host_snapshot++;
    repeat(i, MAX_CHARACTER)
    {
        if(main_character_on[i]) pack_character(i, word);
        netsnap_set(&host_character, i, main_character_on[i] ? word : NULL, host_character_spawned[i] != main_character_spawned[i], host_snapshot);
        host_character_spawned[i] = main_character_spawned[i];
    }
    repeat(i, MAX_PARTICLE)
    {
        if(main_particle_on[i]) pack_particle(i, word);
        netsnap_set(&host_particle, i, main_particle_on[i] ? word : NULL, host_particle_spawned[i] != main_particle_spawned[i], host_snapshot);
        host_particle_spawned[i] = main_particle_spawned[i];
    }
}

static void host_send_snapshot(NET* net, int client)
{
    // <ZZ> Sends a client what changed since the last snapshot it has...
    unsigned char* write = mirror_buffer;
    int i, length;
    float shake = screen_shake_amount;

    clip(0.0f, shake, 60.0f);
    write = put_number(write, host_snapshot, 4);
    write = put_number(write, main_game_frame, 4);
    write = put_number(write, room_number, 1);
    write = put_number(write, pause_active ? 1 : 0, 1);
    repeat(i, MAX_LOCAL_PLAYER)
    {
        write = put_number(write, (local_player_character[i] < MAX_CHARACTER) ? local_player_character[i] : 255, 1);
    }
    write = put_number(write, (screen_shake_timer > 0) ? screen_shake_timer : 0, 2);
    write = put_number(write, (unsigned int) (shake * 1000.0f), 2);
    write = put_number(write, pack_value(room_water_level, POSITION_SCALE), 2);
    write = put_number(write, room_water_type, 1);
    write = put_number(write, host_num_sound, 1);
    repeat(i, host_num_sound)
    {
        write = put_number(write, host_sound[i].file, 4);
        write = put_number(write, host_sound[i].volume, 1);
        write = put_number(write, host_sound[i].pitch, 2);
        write = put_number(write, host_sound[i].xy, 4);
        write = put_number(write, host_sound[i].z, 2);
    }
    length = netsnap_write(&host_character, client_confirmed[client], write, (int) (mirror_buffer + MIRROR_MAX_MESSAGE - write));
    if(length < 0) return;
    write += length;
    length = netsnap_write(&host_particle, client_confirmed[client], write, (int) (mirror_buffer + MIRROR_MAX_MESSAGE - write));
    if(length < 0) return;
    write += length;
    net_send(net, client, NET_UNRELIABLE, NETWORK_MSG_SNAPSHOT, mirror_buffer, (int) (write - mirror_buffer));
}

static void host_send_room(NET* net, int client, unsigned char playing)
{
    // <ZZ> Tells a client which room we're in, or that we aren't playing...
    unsigned char* write = mirror_buffer;
    int i, j;

    write = put_number(write, playing ? room_number : 0, 1);
    if(playing)
    {
        write = put_number(write, room_turn, 2);
        write = put_number(write, mirror_file_id(room_srf), 4);
        write = put_number(write, mirror_file_id(room_ddd), 4);
        memcpy(write, map_room_data[room_map_room]+4, 36);
        write += 36;
        repeat(i, 32)
        {
            write = put_number(write, mirror_file_id(room_texture[i]), 4);
        }
        repeat(i, 3)
        {
            repeat(j, MAX_WATER_FRAME)
            {
                if(i != MIRROR_SAND || j == 0) write = put_number(write, mirror_file_id(water_texture[i][j]), 4);
            }
        }
    }
    net_send(net, client, NET_RELIABLE, NETWORK_MSG_ROOM, mirror_buffer, (int) (write - mirror_buffer));
}

static void host_send_map(NET* net, int client)
{
    // <ZZ> Tells a client about all of the rooms, unless there are too many: then its map only
    //      has the one it's in...
    unsigned char* write = mirror_buffer;
    int i;
    if(4 + num_map_room*40 > MIRROR_MAX_MESSAGE) return;
    write = put_number(write, num_map_room, 2);
    write = put_number(write, room_map_room, 2);
    repeat(i, num_map_room)
    {
        write = put_number(write, mirror_file_id(model_slot_get_ptr(map_room_data[i])), 4);
        memcpy(write, map_room_data[i]+4, 36);
        write += 36;
    }
    net_send(net, client, NET_RELIABLE, NETWORK_MSG_MAP, mirror_buffer, (int) (write - mirror_buffer));
}

static void host_send_music(NET* net, int client)
{
    unsigned char* write = mirror_buffer;
    write = put_number(write, mirror_file_id(music_file), 4);
    write = put_number(write, music_start, 2);
    write = put_number(write, music_play_mode, 1);
    net_send(net, client, NET_RELIABLE, NETWORK_MSG_MUSIC, mirror_buffer, (int) (write - mirror_buffer));
}

void mirror_host_client_joined(int client)
{
    // <ZZ> A client joined, and knows nothing yet...
    client_confirmed[client] = 0;
    client_room[client] = -1;
    client_music[client] = 0;
}

void mirror_host_client_confirmed(int client, unsigned int snapshot)
{
    if(snapshot > client_confirmed[client] && snapshot <= host_snapshot) client_confirmed[client] = snapshot;
}

unsigned short mirror_host_turn_since(unsigned char room)
{
    // <ZZ> Changing rooms turns the camera.  Until a client is in the new room too, its camera
    //      hasn't turned yet...
    return (room != 0 && room != room_number) ? room_turn : 0;
}

void mirror_host_update(NET* net)
{
    // <ZZ> Sends clients whatever is due.  Called once per frame, after the game moved...
    unsigned char playing, due;
    int i, clients = net_peer_count(net) - 1;

    camera_turn = 0;            // It only belongs to a new room if both happen in the same frame
    if(clients < 1)
    {
        host_ready = FALSE;
        host_num_sound = 0;
        return;
    }
    if(!host_ready)
    {
        if(host_character.word == NULL && !netsnap_source_setup(&host_character, MAX_CHARACTER, CHAR_NUM_WORD)) return;
        if(host_particle.word == NULL && !netsnap_source_setup(&host_particle, MAX_PARTICLE, PART_NUM_WORD)) return;
        host_ready = TRUE;
    }

    playing = (play_game_active && room_srf && room_map_room >= 0);
    due = (playing && main_game_frame - host_last_frame >= MIRROR_INTERVAL);
    if(due)
    {
        host_take_snapshot();
        host_last_frame = main_game_frame;
    }
    for(i = 1; i < NET_MAX_PEERS; i++)
    {
        if(net_peer_active(net, i))
        {
            if(client_room[i] != (playing ? room_number : 0))
            {
                if(playing) host_send_map(net, i);
                host_send_room(net, i, playing);
                client_room[i] = playing ? room_number : 0;
            }
            if(playing && client_music[i] != music_number)
            {
                host_send_music(net, i);
                client_music[i] = music_number;
            }
            if(due) host_send_snapshot(net, i);
        }
    }
    if(due || !playing) host_num_sound = 0;
}


//-----------------------------------------------------------------------------------------------
// A client's side: what the host told us
//-----------------------------------------------------------------------------------------------
typedef struct
{
    unsigned int game_frame;                    // The host's main_game_frame
    unsigned char paused;
    unsigned short player_character[MAX_LOCAL_PLAYER];
    short shake_timer;
    float shake_amount;
    float water_level;
    unsigned char water_type;
    unsigned char heard;                        // Played its sounds already
    int num_sound;
    MIRROR_SOUND sound[MIRROR_MAX_SOUND];
    unsigned int character[MAX_CHARACTER][CHAR_NUM_WORD];
    unsigned int particle[MAX_PARTICLE][PART_NUM_WORD];
} MIRROR_FRAME;

unsigned char mirror_active = FALSE;
unsigned char mirror_in_lobby = FALSE;
unsigned short mirror_player_character[MAX_LOCAL_PLAYER] = {MAX_CHARACTER, MAX_CHARACTER, MAX_CHARACTER, MAX_CHARACTER};
static NETSNAP_VIEW view_character;             // The newest snapshot
static NETSNAP_VIEW view_particle;
static unsigned int view_snapshot = 0;
static unsigned int view_count = 0;            // How many we got, for the log
static double view_bytes = 0.0;
static int view_most_bytes = 0;
static unsigned int still_count = 0;           // How often everything stood still as no snapshots came, for the log
static double still_time = 0.0;                 // ...and for how long, in game updates
static double still_last = 0.0;
static unsigned char still_now = FALSE;
static MIRROR_FRAME* frame_list = NULL;         // The last ones, oldest at frame_first
static int frame_first = 0;
static int frame_count = 0;
static unsigned char wait_room[512];            // The last room message, until a snapshot from that room comes
static int wait_room_length = 0;
static unsigned char* wait_map = NULL;          // The last map message, for the same room
static int wait_map_length = 0;

static void client_forget_map(void)
{
    free(wait_map);
    wait_map = NULL;
    wait_map_length = 0;
}

static unsigned char view_room = 0;             // The number of the room we built
static unsigned char left_room = 0;             // ...before we lost the connection
static unsigned char camera_must_jump = FALSE;  // First frame in a room
static double clock_frame = 0.0;                // The host's game frame...
static double clock_when = 0.0;                 // ...at this time of ours...
static double clock_speed = 1.0;                // ...and how fast it goes on:  slower on a slow computer

static double clock_now(void)
{
    // <ZZ> The time in game updates...
    return (double) SDL_GetPerformanceCounter() * 62.5 / (double) SDL_GetPerformanceFrequency();
}

static double clock_host(double now)
{
    // <ZZ> The host's game frame at a time of ours, as far as we can tell...
    return clock_frame + (now - clock_when) * clock_speed;
}

static MIRROR_FRAME* frame_get(int number)
{
    return &frame_list[(frame_first + number) % MIRROR_MAX_FRAME];
}

unsigned int mirror_client_snapshot(void)   { return view_snapshot; }
unsigned char mirror_client_room(void)      { return view_room; }

static void client_open_window(char* name, float x, float y)
{
    // <ZZ> Opens a window, as main() opens the first one...
    unsigned char* script = sdf_find_filetype(name, SDF_FILE_IS_RUN);
    int i;
    promotion_count = 0;
    if(script)
    {
        obj_spawn(WINDOW, x, y, 1.0f, sdf_index_get_data(script), MAX_WINDOW);
        repeat(i, promotion_count)
        {
            promote_window(promotion_buffer[i]);
        }
    }
    promotion_count = 0;
}

static void client_close_windows(void)
{
    while(main_used_window_count > 0)
    {
        obj_destroy(main_window_data[main_window_order[0]]);
    }
    input_active = FALSE;
    enchant_cursor_active = FALSE;
    mouse_draw = TRUE;
}

static void client_open_windows(void)
{
    // <ZZ> Replaces our own menus with the windows a client has: messages, and one to leave...
    //      The others come from the host (winshare.c).
    client_close_windows();
    client_open_window("WMESSAGE", virtual_x / 2, virtual_y / 2);
    client_open_window("WREMOTE", virtual_x / 2, virtual_y / 2);
}

void mirror_client_enter_lobby(void)
{
    // <ZZ> The host has a window for us, but no game yet...
    if(mirror_active || mirror_in_lobby) return;
    log_message("INFO:   Showing the host's windows");
    mirror_in_lobby = TRUE;
    play_game_active = FALSE;
    obj_poof_all(CHARACTER);
    obj_poof_all(PARTICLE);
    play_music(NULL, 0, MUSIC_STOP);
    client_open_windows();
}

void mirror_client_leave_lobby(void)
{
    // <ZZ> The host went back to its menu, so we do too...
    if(!mirror_in_lobby) return;
    log_message("INFO:   No longer showing the host's windows");
    mirror_in_lobby = FALSE;
    client_close_windows();
    client_open_window("WNETGAME", virtual_x / 2, virtual_y / 2);
}

static void client_enter(void)
{
    // <ZZ> Puts away our own menus and game, to show the host's...
    log_message("INFO:   Showing the host's game");
    if(!mirror_in_lobby) client_open_windows();
    mirror_in_lobby = FALSE;
    obj_poof_all(CHARACTER);
    obj_poof_all(PARTICLE);
    play_game_active = TRUE;
    camera_rotation_xy[X] = 32000;              // As when starting a game here
    mirror_active = TRUE;
}

void mirror_client_leave(unsigned char open_menu)
{
    // <ZZ> Stops showing the host's game...  Forgets everything if we aren't connected any more
    //      (open_menu is FALSE if a script is leaving and opens the menu itself).
    int i;
    wait_room_length = 0;
    view_room = 0;
    left_room = 0;
    frame_count = 0;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        mirror_player_character[i] = MAX_CHARACTER;
    }
    if(open_menu) mirror_client_leave_lobby();
    mirror_in_lobby = FALSE;
    if(!mirror_active) return;
    log_message("INFO:   No longer showing the host's game");
    mirror_active = FALSE;
    play_game_active = FALSE;
    pause_active = FALSE;
    obj_poof_all(CHARACTER);
    obj_poof_all(PARTICLE);
    play_music(NULL, 0, MUSIC_STOP);
    num_map_room = 0;
    if(open_menu)
    {
        client_close_windows();
        client_open_window("WNETGAME", virtual_x / 2, virtual_y / 2);
    }
}

void mirror_client_forget(void)
{
    // <ZZ> We're not in that network game any more...
    netsnap_view_free(&view_character);
    netsnap_view_free(&view_particle);
    client_forget_map();
    free(frame_list);
    frame_list = NULL;
    view_snapshot = 0;
    if(view_count > 0) log_message("INFO:   Got %u snapshots, %.0f bytes on average, %d at most", view_count, view_bytes / view_count, view_most_bytes);
    if(view_count > 0) log_message("INFO:   Stood still %u times, %.0f ms in all", still_count, still_time * 16.0);
    view_count = 0;
    view_bytes = 0.0;
    view_most_bytes = 0;
    still_count = 0;
    still_time = 0.0;
    still_now = FALSE;
}

void mirror_client_restart(void)
{
    // <ZZ> We lost the connection, but try to get back in.  Everything stays as we last saw it,
    //      until the host tells us all of it again...
    mirror_client_forget();
    frame_count = 0;
    wait_room_length = 0;
    if(view_room) left_room = view_room;
    view_room = 0;
}

static void client_build_map(void)
{
    // <ZZ> Fills in the other rooms, if we know them...
    MIRROR_READER reader;
    const unsigned char* first;
    int i, rooms, current;
    if(wait_map == NULL) return;
    reader.read = wait_map;
    reader.end = wait_map + wait_map_length;
    reader.bad = FALSE;
    rooms = (int) get_number(&reader, 2);
    current = (int) get_number(&reader, 2);
    if(reader.bad || rooms > MAX_MAP_ROOM || current >= rooms || reader.end - reader.read != rooms*40) return;
    first = reader.read;
    repeat(i, rooms)
    {
        if(mirror_file_find(get_number(&reader, 4), SDF_FILE_IS_SRF) == NULL)
        {
            // Can't draw it, so keep just the room we're in...
            log_message("ERROR:  The host's map has a room we don't have");
            return;
        }
        reader.read += 36;
    }
    reader.read = first;
    repeat(i, rooms)
    {
        model_slot_set_ptr(map_room_data[i], mirror_file_find(get_number(&reader, 4), SDF_FILE_IS_SRF));
        memcpy(map_room_data[i]+4, reader.read, 36);
        reader.read += 36;
    }
    num_map_room = (unsigned short) rooms;
    map_current_room = (unsigned short) current;
}

static unsigned char client_build_room(void)
{
    // <ZZ> Builds the room from the room message we got...  Returns FALSE if we can't.
    MIRROR_READER reader = {wait_room, wait_room + wait_room_length, FALSE};
    unsigned char* srf_file;
    unsigned char* ddd_file;
    unsigned char* data;
    unsigned short turn;
    unsigned char number;
    int i, j;

    wait_room_length = 0;
    number = (unsigned char) get_number(&reader, 1);
    turn = (unsigned short) get_number(&reader, 2);
    srf_file = mirror_file_find(get_number(&reader, 4), SDF_FILE_IS_SRF);
    ddd_file = mirror_file_find(get_number(&reader, 4), SDF_FILE_IS_DDD);
    if(srf_file == NULL || ddd_file == NULL || reader.end - reader.read < 36)
    {
        log_message("ERROR:  The host is in a room we don't have");
        return FALSE;
    }

    // It's the only one on our map...
    num_map_room = 1;
    map_current_room = 0;
    model_slot_set_ptr(map_room_data[0], srf_file);
    memcpy(map_room_data[0]+4, reader.read, 36);
    reader.read += 36;
    memset(map_room_data[0]+14, 255, 10);       // The rooms behind the doors
    room_spawn_objects = FALSE;
    room_uncompress(srf_file, roombuffer, ddd_file, *((unsigned short*) (map_room_data[0]+8)), map_room_data[0]+24, map_room_data[0]+32, map_room_data[0][30], map_room_data[0][10], map_room_data[0][10]);
    room_spawn_objects = TRUE;

    repeat(i, 32)
    {
        data = mirror_file_find(get_number(&reader, 4), SDF_FILE_IS_RGB);
        if(data)
        {
            memcpy(roombuffer + (*((unsigned int*) (roombuffer+SRF_TEXTURE_OFFSET))) + (i<<3), data+2, 4);
        }
    }
    repeat(i, 3)
    {
        repeat(j, MAX_WATER_FRAME)
        {
            if(i == MIRROR_SAND && j > 0) break;
            data = mirror_file_find(get_number(&reader, 4), SDF_FILE_IS_RGB);
            if(data)
            {
                memcpy((i == MIRROR_WATER) ? &texture_water[j] : (i == MIRROR_SHIMMER) ? &texture_shimmer[j] : &texture_sand, data+2, 4);
            }
        }
    }

    client_build_map();
    client_forget_map();        // (The next room may come without one)
    if(!mirror_active) client_enter();
    else if(number != left_room) camera_rotation_xy[X] += turn;
    left_room = 0;
    camera_must_jump = TRUE;
    view_room = number;
    frame_count = 0;
    log_message("INFO:   In the host's room %d (%.31s)", number, (char*) roombuffer);
    return TRUE;
}

static void client_snapshot_arrived(const unsigned char* data, int length)
{
    // <ZZ> Reads a snapshot, and keeps it until it's time to show it...
    MIRROR_READER reader = {data, data + length, FALSE};
    MIRROR_FRAME* frame;
    unsigned int snapshot;
    unsigned char room;
    double now, late;
    int i, used;

    snapshot = get_number(&reader, 4);
    if(reader.bad || snapshot <= view_snapshot) return;
    i = (int) get_number(&reader, 4);
    room = (unsigned char) get_number(&reader, 1);
    if(reader.bad) return;
    if(room != view_room)
    {
        // The host is in another room.  Until we know which one, snapshots are no use; we
        // don't confirm them, so what's in them is sent again...
        if(wait_room_length < 1 || wait_room[0] != room) return;
    }
    if(frame_list == NULL) frame_list = calloc(MIRROR_MAX_FRAME, sizeof(MIRROR_FRAME));
    if(view_character.word == NULL) netsnap_view_setup(&view_character, MAX_CHARACTER, CHAR_NUM_WORD);
    if(view_particle.word == NULL) netsnap_view_setup(&view_particle, MAX_PARTICLE, PART_NUM_WORD);
    if(frame_list == NULL || view_character.word == NULL || view_particle.word == NULL) return;
    if(room != view_room && !client_build_room()) return;

    if(frame_count == MIRROR_MAX_FRAME)
    {
        frame_first = (frame_first + 1) % MIRROR_MAX_FRAME;
        frame_count--;
    }
    frame = frame_get(frame_count);
    frame->game_frame = (unsigned int) i;
    frame->heard = FALSE;
    frame->paused = get_number(&reader, 1) & 1;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        frame->player_character[i] = (unsigned short) get_number(&reader, 1);
        if(frame->player_character[i] >= MAX_CHARACTER) frame->player_character[i] = MAX_CHARACTER;
    }
    frame->shake_timer = (short) (get_number(&reader, 2) & 32767);
    frame->shake_amount = get_number(&reader, 2) * 0.001f;
    frame->water_level = unpack_low(get_number(&reader, 2), POSITION_SCALE);
    frame->water_type = (unsigned char) get_number(&reader, 1);
    frame->num_sound = (int) get_number(&reader, 1);
    if(frame->num_sound > MIRROR_MAX_SOUND) reader.bad = TRUE;
    for(i = 0; i < frame->num_sound && !reader.bad; i++)
    {
        frame->sound[i].file = get_number(&reader, 4);
        frame->sound[i].volume = (unsigned char) get_number(&reader, 1);
        frame->sound[i].pitch = (unsigned short) get_number(&reader, 2);
        frame->sound[i].xy = get_number(&reader, 4);
        frame->sound[i].z = get_number(&reader, 2);
    }
    if(!reader.bad)
    {
        used = netsnap_read(&view_character, reader.read, (int) (reader.end - reader.read));
        if(used >= 0)
        {
            reader.read += used;
            used = netsnap_read(&view_particle, reader.read, (int) (reader.end - reader.read));
        }
        if(used < 0) reader.bad = TRUE;
    }
    if(reader.bad)
    {
        // Can't happen with a host like us...
        log_message("ERROR:  Got a garbled snapshot from the host");
        return;
    }
    memcpy(frame->character, view_character.word, sizeof(frame->character));
    memcpy(frame->particle, view_particle.word, sizeof(frame->particle));
    view_snapshot = snapshot;
    view_count++;
    view_bytes += length;
    if(length > view_most_bytes) view_most_bytes = length;

    // Work out what the host's clock says.  Snapshots arrive unevenly, so go by many of them...
    now = clock_now();
    late = frame->game_frame - clock_host(now);
    if(frame_count > 0 && frame->game_frame <= frame_get(frame_count-1)->game_frame)
    {
        // The host's clock went back (it can't)...
        frame_list[0] = *frame;
        frame_first = 0;
        frame_count = 0;
    }
    if(frame_count == 0 || late > 30.0 || late < -30.0)
    {
        clock_frame = frame->game_frame;
        if(frame_count == 0) clock_speed = 1.0;
    }
    else
    {
        clock_frame = clock_host(now) + late * 0.1;
        clock_speed += late * 0.003;
        clip(0.1, clock_speed, 4.0);        // It does up to 4 updates at once to catch up
    }
    clock_when = now;
    frame_count++;
}

static void client_music_arrived(const unsigned char* data, int length)
{
    MIRROR_READER reader = {data, data + length, FALSE};
    unsigned int file = get_number(&reader, 4);
    unsigned short start = (unsigned short) get_number(&reader, 2);
    unsigned char mode = (unsigned char) get_number(&reader, 1);
    if(reader.bad) return;
    play_music(mirror_file_find(file, SDF_FILE_IS_MUS), start, mode);
}

void mirror_client_message(int type, const unsigned char* data, int length)
{
    // <ZZ> The host sent us something...
    switch(type)
    {
        case NETWORK_MSG_ROOM:
            if(length < 1 || length > (int) sizeof(wait_room)) break;
            if(data[0] == 0)
            {
                // The host went back to its menus...
                mirror_client_leave(TRUE);
                break;
            }
            // Snapshots say when to go there, so that there's something to see...
            memcpy(wait_room, data, length);
            wait_room_length = length;
            break;
        case NETWORK_MSG_MAP:
            free(wait_map);
            wait_map = malloc(length > 0 ? length : 1);
            wait_map_length = wait_map ? length : 0;
            if(wait_map) memcpy(wait_map, data, length);
            break;
        case NETWORK_MSG_SNAPSHOT:
            client_snapshot_arrived(data, length);
            break;
        case NETWORK_MSG_MUSIC:
            client_music_arrived(data, length);
            break;
    }
}


//-----------------------------------------------------------------------------------------------
// A client's side: showing it
//-----------------------------------------------------------------------------------------------
static float between(float from, float to, float t) { return from + (to - from)*t; }

static unsigned short between_angles(unsigned short from, unsigned short to, float t)
{
    return (unsigned short) (from + (int) (((signed short) (to - from)) * t));
}

static void show_character(int character, const unsigned int* from, const unsigned int* to, float t)
{
    // <ZZ> Fills in a character's data, somewhere between two snapshots...
    unsigned char* data = main_character_data[character];
    unsigned char* script;
    unsigned int value;
    int i, j, frame;
    float x, y, z;

    script = mirror_file_find(from[CHAR_SCRIPT], SDF_FILE_IS_RUN);
    if(!NETSNAP_ALIVE(from) || script == NULL || mirror_file_find(from[CHAR_MODEL], SDF_FILE_IS_RDY) == NULL)
    {
        main_character_on[character] = FALSE;
        return;
    }
    if(!main_character_on[character]) memset(data, 0, CHARACTER_SIZE);
    main_character_on[character] = TRUE;
    main_character_script_start[character] = script;

    // Don't slide things that didn't get there by moving...
    x = unpack_low(from[CHAR_XY], POSITION_SCALE);
    y = unpack_high(from[CHAR_XY], POSITION_SCALE);
    z = unpack_low(from[CHAR_Z_FLOOR], POSITION_SCALE);
    if(from[0] != to[0] || (from[CHAR_FLAGS_MOUNT] >> 16) != (to[CHAR_FLAGS_MOUNT] >> 16) ||
       fabs(unpack_low(to[CHAR_XY], POSITION_SCALE) - x) > MIRROR_JUMP ||
       fabs(unpack_high(to[CHAR_XY], POSITION_SCALE) - y) > MIRROR_JUMP ||
       fabs(unpack_low(to[CHAR_Z_FLOOR], POSITION_SCALE) - z) > MIRROR_JUMP)
    {
        to = from;
    }

    FLOAT_AT(data, 0) = between(x, unpack_low(to[CHAR_XY], POSITION_SCALE), t);
    FLOAT_AT(data, 4) = between(y, unpack_high(to[CHAR_XY], POSITION_SCALE), t);
    FLOAT_AT(data, 8) = between(z, unpack_low(to[CHAR_Z_FLOOR], POSITION_SCALE), t);
    FLOAT_AT(data, 44) = between(unpack_high(from[CHAR_Z_FLOOR], POSITION_SCALE), unpack_high(to[CHAR_Z_FLOOR], POSITION_SCALE), t);
    repeat(i, 9)
    {
        x = unpack_low(from[CHAR_MATRIX + (i>>1)] >> ((i&1)<<4), MATRIX_SCALE);
        y = unpack_low(to[CHAR_MATRIX + (i>>1)] >> ((i&1)<<4), MATRIX_SCALE);
        FLOAT_AT(data, 108 + (i<<2)) = between(x, y, t);
    }
    SHORT_AT(data, 56) = between_angles((unsigned short) from[CHAR_SPIN_FRAME], (unsigned short) to[CHAR_SPIN_FRAME], t);

    // Show the animation frames between the two as well, if it's still the same action...
    frame = (int) (from[CHAR_SPIN_FRAME] >> 16);
    i = (int) (to[CHAR_SPIN_FRAME] >> 16) - frame;
    if(i > 0 && i <= 8 && from[CHAR_MODEL] == to[CHAR_MODEL] && (from[BYTES_ACTION] & 255) == (to[BYTES_ACTION] & 255))
    {
        frame += (int) (i*t + 0.5f);
    }
    SHORT_AT(data, 178) = (unsigned short) frame;

    // The rest is as it was...
    SHORT_AT(data, 182) = (unsigned short) from[CHAR_EYE_MOUTH];
    SHORT_AT(data, 184) = (unsigned short) (from[CHAR_EYE_MOUTH] >> 16);
    SHORT_AT(data, 40) = (unsigned short) from[CHAR_POISON_PETRIFY];
    SHORT_AT(data, 42) = (unsigned short) (from[CHAR_POISON_PETRIFY] >> 16);
    SHORT_AT(data, 168) = (unsigned short) from[CHAR_DAMAGE];
    SHORT_AT(data, 60) = (unsigned short) from[CHAR_FLAGS_MOUNT];
    SHORT_AT(data, 164) = (unsigned short) (from[CHAR_FLAGS_MOUNT] >> 16);
    SHORT_AT(data, 106) = (unsigned short) from[CHAR_RIDER_OWNER];
    SHORT_AT(data, 76) = (unsigned short) (from[CHAR_RIDER_OWNER] >> 16);
    SHORT_AT(data, 62) = (unsigned short) character;            // Its target: not sent
    repeat(i, CHAR_NUM_BYTES)
    {
        repeat(j, 4)
        {
            if(char_byte[i][j] != NONE) data[char_byte[i][j]] = (unsigned char) (from[CHAR_BYTES+i] >> (j*8));
        }
    }
    data[159] = 0;                                              // The end of its name
    repeat(i, CHAR_NUM_MODEL)
    {
        value = from[CHAR_MODEL+i];
        if((i % 6) == 0) value = (unsigned int) mirror_file_address(value, SDF_FILE_IS_RDY);
        else if((i % 6) != 5) value = (unsigned int) mirror_file_address(value, SDF_FILE_IS_RGB);
        memcpy(data + 256 + (i<<2), &value, 4);
    }
}

static void show_particle(int particle, const unsigned int* from, const unsigned int* to, float t)
{
    // <ZZ> Fills in a particle's data, somewhere between two snapshots...
    unsigned char* data = main_particle_data[particle];
    float a, b, x, y, z, move_x, move_y, move_z;
    int address;

    main_particle_on[particle] = NETSNAP_ALIVE(from);
    if(!NETSNAP_ALIVE(from)) return;

    x = unpack_low(from[PART_XY], POSITION_SCALE);
    y = unpack_high(from[PART_XY], POSITION_SCALE);
    z = unpack_low(from[PART_Z_LAST_Z], POSITION_SCALE);
    move_x = unpack_low(to[PART_XY], POSITION_SCALE) - x;
    move_y = unpack_high(to[PART_XY], POSITION_SCALE) - y;
    move_z = unpack_low(to[PART_Z_LAST_Z], POSITION_SCALE) - z;
    if(from[0] != to[0] || ((from[PART_SPIN_FLAGS] ^ to[PART_SPIN_FLAGS]) & ((unsigned int) PART_STUCK_ON << 16)) ||
       fabs(move_x) > MIRROR_PART_JUMP || fabs(move_y) > MIRROR_PART_JUMP || fabs(move_z) > MIRROR_PART_JUMP)
    {
        to = from;
        move_x = move_y = move_z = 0.0f;
    }
    FLOAT_AT(data, 0) = x + move_x*t;
    FLOAT_AT(data, 4) = y + move_y*t;
    FLOAT_AT(data, 8) = z + move_z*t;
    FLOAT_AT(data, 12) = between(unpack_low(from[PART_LAST_XY], POSITION_SCALE), unpack_low(to[PART_LAST_XY], POSITION_SCALE), t);
    FLOAT_AT(data, 16) = between(unpack_high(from[PART_LAST_XY], POSITION_SCALE), unpack_high(to[PART_LAST_XY], POSITION_SCALE), t);
    FLOAT_AT(data, 20) = between(unpack_high(from[PART_Z_LAST_Z], POSITION_SCALE), unpack_high(to[PART_Z_LAST_Z], POSITION_SCALE), t);
    memcpy(&a, &from[PART_LENGTH], 4);
    memcpy(&b, &to[PART_LENGTH], 4);
    FLOAT_AT(data, 36) = between(a, b, t);
    memcpy(&a, &from[PART_WIDTH], 4);
    memcpy(&b, &to[PART_WIDTH], 4);
    FLOAT_AT(data, 40) = between(a, b, t);
    address = mirror_file_address(from[PART_IMAGE], SDF_FILE_IS_RGB);
    memcpy(data+44, &address, 4);
    memcpy(data+48, &from[PART_COLOR], 4);
    SHORT_AT(data, 56) = between_angles((unsigned short) from[PART_SPIN_FLAGS], (unsigned short) to[PART_SPIN_FLAGS], t);
    SHORT_AT(data, 60) = (unsigned short) (from[PART_SPIN_FLAGS] >> 16);
    data[79] = (unsigned char) between((float) (from[PART_ALPHA_STUCK] & 255), (float) (to[PART_ALPHA_STUCK] & 255), t);
    data[64] = (unsigned char) (from[PART_ALPHA_STUCK] >> 8);
    SHORT_AT(data, 86) = (unsigned short) (from[PART_ALPHA_STUCK] >> 16);
    memcpy(data+68, &from[PART_BONE_OFFSET], 6);
    SHORT_AT(data, 62) = MAX_CHARACTER;
    SHORT_AT(data, 76) = MAX_CHARACTER;
    main_particle_script_start[particle] = NULL;
}

static void count_still(double when)
{
    // <ZZ> Keeps track of how well the connection does: when is what we'd like to show...
    double now = clock_now();
    MIRROR_FRAME* newest = frame_get(frame_count-1);
    if(!newest->paused && when > newest->game_frame + 1.0)
    {
        if(still_now) still_time += now - still_last;
        else still_count++;
        still_now = TRUE;
    }
    else still_now = FALSE;
    still_last = now;
}

void mirror_client_log_still(void)
{
    // <ZZ> For the tests, to see what a part of a game was like...
    if(mirror_active) log_message("INFO:   Until now it stood still %u times, %.0f ms in all", still_count, still_time * 16.0);
}

static void play_frame_sounds(MIRROR_FRAME* frame)
{
    unsigned char* file;
    float xyz[3];
    int i;
    if(frame->heard) return;
    frame->heard = TRUE;
    repeat(i, frame->num_sound)
    {
        file = mirror_file_find(frame->sound[i].file, SDF_FILE_IS_RAW);
        if(file)
        {
            xyz[X] = unpack_low(frame->sound[i].xy, POSITION_SCALE);
            xyz[Y] = unpack_high(frame->sound[i].xy, POSITION_SCALE);
            xyz[Z] = unpack_low(frame->sound[i].z, POSITION_SCALE);
            play_sound_at(file, frame->sound[i].volume, frame->sound[i].pitch, xyz);
        }
    }
}

void mirror_client_frame(void)
{
    // <ZZ> Puts everything where it was MIRROR_DELAY updates ago in the host's game...
    MIRROR_FRAME* from;
    MIRROR_FRAME* to;
    double when;
    float t;
    int i, number;

    if(frame_count < 1) return;
    when = clock_host(clock_now()) - MIRROR_DELAY;
    count_still(when);
    number = 0;
    while(number+1 < frame_count && frame_get(number+1)->game_frame <= when)
    {
        play_frame_sounds(frame_get(number));
        number++;
    }
    from = frame_get(number);
    to = (number+1 < frame_count) ? frame_get(number+1) : from;
    play_frame_sounds(from);
    t = 0.0f;
    if(to != from && when > from->game_frame)
    {
        t = (float) ((when - from->game_frame) / (to->game_frame - from->game_frame));
        clip(0.0f, t, 1.0f);
    }

    pause_active = from->paused;
    room_water_level = from->water_level;
    room_water_type = from->water_type;
    if(from->shake_timer > screen_shake_timer)
    {
        screen_shake_timer = from->shake_timer;
        screen_shake_amount = from->shake_amount;
    }
    repeat(i, MAX_CHARACTER)
    {
        show_character(i, from->character[i], to->character[i], t);
    }
    repeat(i, MAX_PARTICLE)
    {
        show_particle(i, from->particle[i], to->particle[i], t);
    }
    character_bone_frame_all();
    repeat(i, MAX_PARTICLE)
    {
        if(main_particle_on[i] && (SHORT_AT(main_particle_data[i], 60) & PART_STUCK_ON))
        {
            main_particle_on[i] = particle_update_stuck((unsigned short) i);
        }
    }

    // We're player 1 here, whatever our number is on the host.  Without a character (or with a
    // defeated one) we look at somebody else's...
    number = network_player_number();
    repeat(i, MAX_LOCAL_PLAYER)
    {
        mirror_player_character[i] = from->player_character[i];
        local_player_character[i] = MAX_CHARACTER;
    }
    if(number >= 0 && number < MAX_LOCAL_PLAYER) local_player_character[0] = mirror_player_character[number];
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(local_player_character[0] < MAX_CHARACTER && main_character_on[local_player_character[0]]) break;
        local_player_character[0] = mirror_player_character[i];
    }
    if(camera_must_jump)
    {
        display_camera_position(1, 1.0f, 0.0f, 0.0f);
        camera_must_jump = FALSE;
    }
}

//-----------------------------------------------------------------------------------------------
