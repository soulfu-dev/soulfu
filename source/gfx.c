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

// <ZZ> The renderer.  The game was written for OpenGL 1.x: glBegin/glVertex immediate mode,
//      the matrix stacks and fixed-function texturing, alpha test, fog, flat shading and clip
//      planes.  This file does the same on OpenGL 3.3 core or OpenGL ES 3.0.
//
//      Vertices are moved into eye space by the current modelview matrix as they come in,
//      as OpenGL 1.x did, and collected in a batch.  Fans, strips and quads become separate
//      triangles and line loops become lines, so primitives of one kind join the same
//      batch.  Each vertex also carries the depth range and whether it is textured, so
//      those don't split batches.  The batch is drawn (gfx_flush) before anything changes
//      how it would be drawn: the projection, a shader setting, another texture for
//      textured vertices, or GL state such as blending, which callers change only after
//      calling gfx_flush.  Drawing order stays the same.
//
//      gfx_setup                 - Compiles the shader and makes the vertex buffer
//      gfx_flush                 - Draws what has been collected
//      gfx_begin ... gfx_end     - Immediate mode drawing (glBegin, glVertex, glColor...)
//      gfx_texture ... gfx_depth_range - Fixed-function state the shader does
//      gfx_matrix_mode ...       - The matrix stacks (glMatrixMode, glLoadIdentity...)
//      gfx_project               - Where a point lands on the screen (was GL feedback mode)

#include "soulfu.h"

//-----------------------------------------------------------------------------------------------
// OpenGL 3.3 functions.  Windows' opengl32 only has OpenGL 1.1, so on the desktop they are
// looked up when the context exists; OpenGL ES 3.0 libraries have them all.
#ifndef SOULFU_GLES
#define GFX_GL_FUNCTIONS \
    GFX_GL(PFNGLCREATESHADERPROC, glCreateShader) \
    GFX_GL(PFNGLSHADERSOURCEPROC, glShaderSource) \
    GFX_GL(PFNGLCOMPILESHADERPROC, glCompileShader) \
    GFX_GL(PFNGLGETSHADERIVPROC, glGetShaderiv) \
    GFX_GL(PFNGLGETSHADERINFOLOGPROC, glGetShaderInfoLog) \
    GFX_GL(PFNGLDELETESHADERPROC, glDeleteShader) \
    GFX_GL(PFNGLCREATEPROGRAMPROC, glCreateProgram) \
    GFX_GL(PFNGLATTACHSHADERPROC, glAttachShader) \
    GFX_GL(PFNGLBINDATTRIBLOCATIONPROC, glBindAttribLocation) \
    GFX_GL(PFNGLLINKPROGRAMPROC, glLinkProgram) \
    GFX_GL(PFNGLGETPROGRAMIVPROC, glGetProgramiv) \
    GFX_GL(PFNGLGETPROGRAMINFOLOGPROC, glGetProgramInfoLog) \
    GFX_GL(PFNGLUSEPROGRAMPROC, glUseProgram) \
    GFX_GL(PFNGLGETUNIFORMLOCATIONPROC, glGetUniformLocation) \
    GFX_GL(PFNGLUNIFORM1IPROC, glUniform1i) \
    GFX_GL(PFNGLUNIFORM1FPROC, glUniform1f) \
    GFX_GL(PFNGLUNIFORM2FPROC, glUniform2f) \
    GFX_GL(PFNGLUNIFORM4FPROC, glUniform4f) \
    GFX_GL(PFNGLUNIFORMMATRIX4FVPROC, glUniformMatrix4fv) \
    GFX_GL(PFNGLGENBUFFERSPROC, glGenBuffers) \
    GFX_GL(PFNGLBINDBUFFERPROC, glBindBuffer) \
    GFX_GL(PFNGLBUFFERDATAPROC, glBufferData) \
    GFX_GL(PFNGLGENVERTEXARRAYSPROC, glGenVertexArrays) \
    GFX_GL(PFNGLBINDVERTEXARRAYPROC, glBindVertexArray) \
    GFX_GL(PFNGLENABLEVERTEXATTRIBARRAYPROC, glEnableVertexAttribArray) \
    GFX_GL(PFNGLVERTEXATTRIBPOINTERPROC, glVertexAttribPointer)
#define GFX_GL(type, name) static type gfx_##name = NULL;
GFX_GL_FUNCTIONS
#undef GFX_GL
#define glCreateShader              gfx_glCreateShader
#define glShaderSource              gfx_glShaderSource
#define glCompileShader             gfx_glCompileShader
#define glGetShaderiv               gfx_glGetShaderiv
#define glGetShaderInfoLog          gfx_glGetShaderInfoLog
#define glDeleteShader              gfx_glDeleteShader
#define glCreateProgram             gfx_glCreateProgram
#define glAttachShader              gfx_glAttachShader
#define glBindAttribLocation        gfx_glBindAttribLocation
#define glLinkProgram               gfx_glLinkProgram
#define glGetProgramiv              gfx_glGetProgramiv
#define glGetProgramInfoLog         gfx_glGetProgramInfoLog
#define glUseProgram                gfx_glUseProgram
#define glGetUniformLocation        gfx_glGetUniformLocation
#define glUniform1i                 gfx_glUniform1i
#define glUniform1f                 gfx_glUniform1f
#define glUniform2f                 gfx_glUniform2f
#define glUniform4f                 gfx_glUniform4f
#define glUniformMatrix4fv          gfx_glUniformMatrix4fv
#define glGenBuffers                gfx_glGenBuffers
#define glBindBuffer                gfx_glBindBuffer
#define glBufferData                gfx_glBufferData
#define glGenVertexArrays           gfx_glGenVertexArrays
#define glBindVertexArray           gfx_glBindVertexArray
#define glEnableVertexAttribArray   gfx_glEnableVertexAttribArray
#define glVertexAttribPointer       gfx_glVertexAttribPointer
#endif

//-----------------------------------------------------------------------------------------------
// The shader.  Everything the fixed-function pipeline did for the game, chosen by uniforms...
static const char* gfx_vertex_shader =
    "in vec3 a_position;\n"         // Already in eye space
    "in vec2 a_texpos;\n"
    "in vec4 a_color;\n"
    "in vec2 a_depth_range;\n"     // glDepthRange
    "in float a_textured;\n"       // GL_TEXTURE_2D on, with GL_MODULATE
    "uniform mat4 u_projection;\n"
    "uniform float u_point_size;\n"
    "out vec3 v_eye;\n"
    "out vec2 v_texpos;\n"
    "out vec4 v_color;\n"
    "flat out vec4 v_flat_color;\n"     // The color of the last vertex, as GL_FLAT shading
    "flat out float v_textured;\n"
    "void main()\n"
    "{\n"
    "    v_eye = a_position;\n"
    "    v_texpos = a_texpos;\n"
    "    v_color = a_color;\n"
    "    v_flat_color = a_color;\n"
    "    v_textured = a_textured;\n"
    "    gl_PointSize = u_point_size;\n"
    "    vec4 position = u_projection * vec4(a_position, 1.0);\n"
         // Depth from -w..w to the range, as glDepthRange maps it from 0..1 (GL's own range stays 0..1)
    "    position.z = (2.0*a_depth_range.x - 1.0)*position.w + (a_depth_range.y - a_depth_range.x)*(position.z + position.w);\n"
    "    gl_Position = position;\n"
    "}\n";

static const char* gfx_fragment_shader =
    "in vec3 v_eye;\n"
    "in vec2 v_texpos;\n"
    "in vec4 v_color;\n"
    "flat in vec4 v_flat_color;\n"
    "flat in float v_textured;\n"
    "uniform sampler2D u_texture;\n"
    "uniform int u_flat;\n"             // glShadeModel(GL_FLAT)
    "uniform float u_alpha_ref;\n"      // GL_ALPHA_TEST with GL_GREATER, -1 when off
    "uniform int u_fog;\n"              // Linear GL_FOG by eye distance
    "uniform vec4 u_fog_color;\n"
    "uniform vec2 u_fog_range;\n"       // Start and end
    "uniform int u_clip;\n"             // GL_CLIP_PLANE0, in eye space
    "uniform vec4 u_clip_plane;\n"
    "out vec4 o_color;\n"
    "void main()\n"
    "{\n"
    "    vec4 color = (u_flat != 0) ? v_flat_color : v_color;\n"
    "    if(u_clip != 0 && dot(u_clip_plane, vec4(v_eye, 1.0)) < 0.0) discard;\n"
    "    if(v_textured > 0.5) color *= texture(u_texture, v_texpos);\n"
    "    if(color.a <= u_alpha_ref) discard;\n"
    "    if(u_fog != 0)\n"
    "    {\n"
    "        float f = clamp((u_fog_range.y - abs(v_eye.z)) / (u_fog_range.y - u_fog_range.x), 0.0, 1.0);\n"
    "        color.rgb = mix(u_fog_color.rgb, color.rgb, f);\n"
    "    }\n"
    "    o_color = color;\n"
    "}\n";

#define GFX_ATTRIBUTE_POSITION  0
#define GFX_ATTRIBUTE_TEXPOS    1
#define GFX_ATTRIBUTE_COLOR     2
#define GFX_ATTRIBUTE_DEPTH     3
#define GFX_ATTRIBUTE_TEXTURED  4

static GLuint gfx_program = 0;
static GLuint gfx_buffer = 0;
static GLuint gfx_vertex_array = 0;
static GLint gfx_uniform_projection, gfx_uniform_point_size, gfx_uniform_texture;
static GLint gfx_uniform_flat, gfx_uniform_alpha_ref, gfx_uniform_fog, gfx_uniform_fog_color;
static GLint gfx_uniform_fog_range, gfx_uniform_clip, gfx_uniform_clip_plane;

//-----------------------------------------------------------------------------------------------
// The batch...
typedef struct
{
    float xyz[3];           // Eye space
    float uv[2];
    unsigned char rgba[4];
    float depth_range[2];
    unsigned char textured[4];  // Only the first is used, the rest keep floats aligned
} GFX_VERTEX;

static GFX_VERTEX* gfx_batch = NULL;    // Vertices waiting to be drawn
static int gfx_batch_count = 0;
static int gfx_batch_size = 0;
static GLenum gfx_batch_mode = GL_TRIANGLES;    // GL_POINTS, GL_LINES or GL_TRIANGLES
static int gfx_mode = -1;                       // What gfx_begin is drawing, -1 if nothing
static int gfx_first = 0;                       // Where its vertices start in the batch
static float gfx_current_uv[2] = {0.0f, 0.0f};
static unsigned char gfx_current_rgba[4] = {255, 255, 255, 255};
static float gfx_current_depth_range[2] = {0.0f, 1.0f};
static unsigned char gfx_current_textured = FALSE;      // For the primitive being drawn
static GFX_VERTEX* gfx_scratch = NULL;                  // For gfx_end
static int gfx_scratch_size = 0;

// Shader state, and whether the shader has been told...
static unsigned char gfx_textured = FALSE;
static unsigned int gfx_bound_texture = 0;      // What the game picked
static unsigned int gfx_gl_texture = 0;         // What OpenGL has bound
static unsigned char gfx_batch_textured = FALSE;    // Whether the batch has textured vertices
static unsigned char gfx_flat_shading = FALSE;
static unsigned char gfx_alpha_test_on = FALSE;
static float gfx_alpha_ref_value = 0.0f;
static unsigned char gfx_fog_on = FALSE;
static float gfx_fog_color[4] = {1.0f, 1.0f, 1.0f, 1.0f};
static float gfx_fog_start = 0.0f, gfx_fog_end = 1.0f;
static unsigned char gfx_clip_on = FALSE;
static float gfx_clip_eye[4] = {0.0f, 0.0f, 0.0f, 0.0f};
static float gfx_point_size_value = 1.0f;
static unsigned char gfx_uniforms_dirty = TRUE;

// OpenGL state, so asking for what is already set draws nothing...
static int gfx_depth_func = -1;     // 0 for no depth test
static int gfx_depth_mask = -1;
static int gfx_cull_face = -1;      // 0 for no culling, else the front face
static int gfx_blend_source = -1;   // 0 for no blending
static int gfx_blend_dest = -1;

// The matrix stacks...
#define GFX_STACK_DEPTH 32
static float gfx_stack[2][GFX_STACK_DEPTH][16];
static int gfx_stack_top[2] = {0, 0};
static int gfx_matrix_current = GFX_MODELVIEW;
#define gfx_matrix(MODE) (gfx_stack[MODE][gfx_stack_top[MODE]])

//-----------------------------------------------------------------------------------------------
static GLuint gfx_compile(GLenum type, const char* body)
{
    // <ZZ> Compiles one shader with the version line for this OpenGL...
    const char* source[2];
    GLuint shader;
    GLint ok;
    char log[1024];

#ifdef SOULFU_GLES
    source[0] = "#version 300 es\nprecision highp float;\n";
#else
    source[0] = "#version 330 core\n";
#endif
    source[1] = body;
    shader = glCreateShader(type);
    glShaderSource(shader, 2, source, NULL);
    glCompileShader(shader);
    glGetShaderiv(shader, GL_COMPILE_STATUS, &ok);
    if(!ok)
    {
        glGetShaderInfoLog(shader, sizeof(log), NULL, log);
        log_message("ERROR:  The %s shader didn't compile: %s", (type == GL_VERTEX_SHADER) ? "vertex" : "fragment", log);
        return 0;
    }
    return shader;
}

//-----------------------------------------------------------------------------------------------
unsigned char gfx_setup(void)
{
    // <ZZ> This function gets the renderer ready, once there is an OpenGL context.  Returns
    //      FALSE if it can't...
    GLuint vertex, fragment;
    GLint ok;
    char log[1024];
    int i;

#ifndef SOULFU_GLES
    #define GFX_GL(type, name) \
        gfx_##name = (type) SDL_GL_GetProcAddress(#name); \
        if(gfx_##name == NULL) { log_message("ERROR:  OpenGL has no %s", #name); return FALSE; }
    GFX_GL_FUNCTIONS
    #undef GFX_GL
#endif

    vertex = gfx_compile(GL_VERTEX_SHADER, gfx_vertex_shader);
    fragment = gfx_compile(GL_FRAGMENT_SHADER, gfx_fragment_shader);
    if(vertex == 0 || fragment == 0) return FALSE;
    gfx_program = glCreateProgram();
    glAttachShader(gfx_program, vertex);
    glAttachShader(gfx_program, fragment);
    glBindAttribLocation(gfx_program, GFX_ATTRIBUTE_POSITION, "a_position");
    glBindAttribLocation(gfx_program, GFX_ATTRIBUTE_TEXPOS, "a_texpos");
    glBindAttribLocation(gfx_program, GFX_ATTRIBUTE_COLOR, "a_color");
    glBindAttribLocation(gfx_program, GFX_ATTRIBUTE_DEPTH, "a_depth_range");
    glBindAttribLocation(gfx_program, GFX_ATTRIBUTE_TEXTURED, "a_textured");
    glLinkProgram(gfx_program);
    glDeleteShader(vertex);
    glDeleteShader(fragment);
    glGetProgramiv(gfx_program, GL_LINK_STATUS, &ok);
    if(!ok)
    {
        glGetProgramInfoLog(gfx_program, sizeof(log), NULL, log);
        log_message("ERROR:  The shaders didn't link: %s", log);
        return FALSE;
    }
    glUseProgram(gfx_program);
    gfx_uniform_projection = glGetUniformLocation(gfx_program, "u_projection");
    gfx_uniform_point_size = glGetUniformLocation(gfx_program, "u_point_size");
    gfx_uniform_texture = glGetUniformLocation(gfx_program, "u_texture");
    gfx_uniform_flat = glGetUniformLocation(gfx_program, "u_flat");
    gfx_uniform_alpha_ref = glGetUniformLocation(gfx_program, "u_alpha_ref");
    gfx_uniform_fog = glGetUniformLocation(gfx_program, "u_fog");
    gfx_uniform_fog_color = glGetUniformLocation(gfx_program, "u_fog_color");
    gfx_uniform_fog_range = glGetUniformLocation(gfx_program, "u_fog_range");
    gfx_uniform_clip = glGetUniformLocation(gfx_program, "u_clip");
    gfx_uniform_clip_plane = glGetUniformLocation(gfx_program, "u_clip_plane");
    glUniform1i(gfx_uniform_texture, 0);

    glGenVertexArrays(1, &gfx_vertex_array);
    glBindVertexArray(gfx_vertex_array);
    glGenBuffers(1, &gfx_buffer);
    glBindBuffer(GL_ARRAY_BUFFER, gfx_buffer);
    glEnableVertexAttribArray(GFX_ATTRIBUTE_POSITION);
    glEnableVertexAttribArray(GFX_ATTRIBUTE_TEXPOS);
    glEnableVertexAttribArray(GFX_ATTRIBUTE_COLOR);
    glEnableVertexAttribArray(GFX_ATTRIBUTE_DEPTH);
    glEnableVertexAttribArray(GFX_ATTRIBUTE_TEXTURED);
    glVertexAttribPointer(GFX_ATTRIBUTE_POSITION, 3, GL_FLOAT, GL_FALSE, sizeof(GFX_VERTEX), (void*) offsetof(GFX_VERTEX, xyz));
    glVertexAttribPointer(GFX_ATTRIBUTE_TEXPOS, 2, GL_FLOAT, GL_FALSE, sizeof(GFX_VERTEX), (void*) offsetof(GFX_VERTEX, uv));
    glVertexAttribPointer(GFX_ATTRIBUTE_COLOR, 4, GL_UNSIGNED_BYTE, GL_TRUE, sizeof(GFX_VERTEX), (void*) offsetof(GFX_VERTEX, rgba));
    glVertexAttribPointer(GFX_ATTRIBUTE_DEPTH, 2, GL_FLOAT, GL_FALSE, sizeof(GFX_VERTEX), (void*) offsetof(GFX_VERTEX, depth_range));
    glVertexAttribPointer(GFX_ATTRIBUTE_TEXTURED, 1, GL_UNSIGNED_BYTE, GL_FALSE, sizeof(GFX_VERTEX), (void*) offsetof(GFX_VERTEX, textured));
#ifndef SOULFU_GLES
    glEnable(GL_PROGRAM_POINT_SIZE);    // ES always takes gl_PointSize
#endif

    for(i = 0; i < 2; i++)
    {
        gfx_stack_top[i] = 0;
        gfx_matrix_current = i;
        gfx_load_identity();
    }
    gfx_matrix_current = GFX_MODELVIEW;
    gfx_uniforms_dirty = TRUE;
    gfx_gl_texture = 0;
    gfx_batch_textured = FALSE;
    gfx_depth_func = -1;  gfx_depth_mask = -1;  gfx_cull_face = -1;
    gfx_blend_source = -1;  gfx_blend_dest = -1;
    return TRUE;
}

//-----------------------------------------------------------------------------------------------
void gfx_flush(void)
{
    // <ZZ> This function draws the vertices collected so far...
    if(gfx_batch_count == 0) return;
    if(gfx_uniforms_dirty)
    {
        glUniform1i(gfx_uniform_flat, gfx_flat_shading);
        glUniform1f(gfx_uniform_alpha_ref, gfx_alpha_test_on ? gfx_alpha_ref_value : -1.0f);
        glUniform1i(gfx_uniform_fog, gfx_fog_on);
        glUniform4f(gfx_uniform_fog_color, gfx_fog_color[0], gfx_fog_color[1], gfx_fog_color[2], gfx_fog_color[3]);
        glUniform2f(gfx_uniform_fog_range, gfx_fog_start, gfx_fog_end);
        glUniform1i(gfx_uniform_clip, gfx_clip_on);
        glUniform4f(gfx_uniform_clip_plane, gfx_clip_eye[0], gfx_clip_eye[1], gfx_clip_eye[2], gfx_clip_eye[3]);
        glUniform1f(gfx_uniform_point_size, gfx_point_size_value);
        glUniformMatrix4fv(gfx_uniform_projection, 1, GL_FALSE, gfx_matrix(GFX_PROJECTION));
        gfx_uniforms_dirty = FALSE;
    }
    glBufferData(GL_ARRAY_BUFFER, gfx_batch_count * sizeof(GFX_VERTEX), gfx_batch, GL_STREAM_DRAW);
    glDrawArrays(gfx_batch_mode, 0, gfx_batch_count);
    gfx_batch_count = 0;
    gfx_batch_textured = FALSE;
}

//-----------------------------------------------------------------------------------------------
static GFX_VERTEX* gfx_add(void)
{
    // <ZZ> Makes room for one more vertex in the batch...
    if(gfx_batch_count >= gfx_batch_size)
    {
        gfx_batch_size = (gfx_batch_size == 0) ? 4096 : gfx_batch_size * 2;
        gfx_batch = realloc(gfx_batch, gfx_batch_size * sizeof(GFX_VERTEX));
        if(gfx_batch == NULL)
        {
            log_message("ERROR:  Out of memory for the vertex batch");
            exit(1);
        }
    }
    return &gfx_batch[gfx_batch_count++];
}

//-----------------------------------------------------------------------------------------------
void gfx_begin(int mode)
{
    // <ZZ> This function starts a primitive, like glBegin...
    GLenum batch_mode;

    switch(mode)
    {
        case GFX_POINTS:    batch_mode = GL_POINTS;     break;
        case GFX_LINES:
        case GFX_LINE_LOOP: batch_mode = GL_LINES;      break;
        default:            batch_mode = GL_TRIANGLES;  break;
    }
    if(batch_mode != gfx_batch_mode)
    {
        gfx_flush();
        gfx_batch_mode = batch_mode;
    }

    // A textured primitive needs its texture bound, which draws textured vertices that use
    // another one first.  Untextured ones don't care which texture is bound...
    gfx_current_textured = (gfx_textured && gfx_bound_texture != 0);
    if(gfx_current_textured)
    {
        if(gfx_bound_texture != gfx_gl_texture)
        {
            if(gfx_batch_textured) gfx_flush();
            glBindTexture(GL_TEXTURE_2D, gfx_bound_texture);
            gfx_gl_texture = gfx_bound_texture;
        }
        gfx_batch_textured = TRUE;
    }
    gfx_mode = mode;
    gfx_first = gfx_batch_count;
}

//-----------------------------------------------------------------------------------------------
void gfx_end(void)
{
    // <ZZ> This function ends a primitive, like glEnd.  Its vertices were added as they came,
    //      so now fans, strips, quads and line loops are turned into separate triangles and
    //      lines.  The last vertex of each stays last, as it gives the flat shaded color...
    int count = gfx_batch_count - gfx_first;
    int triangles, i;
    GFX_VERTEX* in;

    if(gfx_mode == GFX_POINTS || gfx_mode == GFX_LINES || gfx_mode == GFX_TRIANGLES)
    {
        gfx_mode = -1;
        return;
    }
    if(gfx_mode == GFX_LINE_LOOP && count < 2) count = 0;
    if(gfx_mode != GFX_LINE_LOOP && count < 3) count = 0;
    if(count == 0)
    {
        gfx_batch_count = gfx_first;
        gfx_mode = -1;
        return;
    }

    // Copy the primitive's vertices out of the way, then write the pieces in their place...
    if(count > gfx_scratch_size)
    {
        in = realloc(gfx_scratch, count * 2 * sizeof(GFX_VERTEX));
        if(in == NULL) { gfx_batch_count = gfx_first;  gfx_mode = -1;  return; }
        gfx_scratch = in;
        gfx_scratch_size = count * 2;
    }
    in = gfx_scratch;
    memcpy(in, &gfx_batch[gfx_first], count * sizeof(GFX_VERTEX));
    gfx_batch_count = gfx_first;
    switch(gfx_mode)
    {
        case GFX_LINE_LOOP:
            for(i = 0; i < count; i++)
            {
                *gfx_add() = in[i];
                *gfx_add() = in[(i+1) % count];
            }
            break;
        case GFX_TRIANGLE_FAN:
            for(i = 1; i < count-1; i++)
            {
                *gfx_add() = in[0];
                *gfx_add() = in[i];
                *gfx_add() = in[i+1];
            }
            break;
        case GFX_TRIANGLE_STRIP:
            triangles = count - 2;
            for(i = 0; i < triangles; i++)
            {
                // Every other triangle swaps its first two vertices to keep its winding
                *gfx_add() = in[(i & 1) ? i+1 : i];
                *gfx_add() = in[(i & 1) ? i : i+1];
                *gfx_add() = in[i+2];
            }
            break;
        case GFX_QUADS:
            for(i = 0; i+3 < count; i += 4)
            {
                *gfx_add() = in[i];
                *gfx_add() = in[i+1];
                *gfx_add() = in[i+2];
                *gfx_add() = in[i];
                *gfx_add() = in[i+2];
                *gfx_add() = in[i+3];
            }
            break;
    }
    gfx_mode = -1;
}

//-----------------------------------------------------------------------------------------------
void gfx_vertex3f(float x, float y, float z)
{
    // <ZZ> This function adds a vertex, moved by the modelview matrix...
    const float* m = gfx_matrix(GFX_MODELVIEW);
    GFX_VERTEX* vertex;
    float w;

    vertex = gfx_add();
    vertex->xyz[X] = m[0]*x + m[4]*y + m[8]*z + m[12];
    vertex->xyz[Y] = m[1]*x + m[5]*y + m[9]*z + m[13];
    vertex->xyz[Z] = m[2]*x + m[6]*y + m[10]*z + m[14];
    w = m[3]*x + m[7]*y + m[11]*z + m[15];
    if(w != 1.0f && w != 0.0f)
    {
        vertex->xyz[X] /= w;
        vertex->xyz[Y] /= w;
        vertex->xyz[Z] /= w;
    }
    vertex->uv[0] = gfx_current_uv[0];
    vertex->uv[1] = gfx_current_uv[1];
    memcpy(vertex->rgba, gfx_current_rgba, 4);
    vertex->depth_range[0] = gfx_current_depth_range[0];
    vertex->depth_range[1] = gfx_current_depth_range[1];
    vertex->textured[0] = gfx_current_textured;
    vertex->textured[1] = 0;  vertex->textured[2] = 0;  vertex->textured[3] = 0;
}

void gfx_vertex3fv(const float* xyz)        { gfx_vertex3f(xyz[0], xyz[1], xyz[2]); }
void gfx_vertex2f(float x, float y)         { gfx_vertex3f(x, y, 0.0f); }
void gfx_vertex2fv(const float* xy)         { gfx_vertex3f(xy[0], xy[1], 0.0f); }
void gfx_texcoord2f(float u, float v)       { gfx_current_uv[0] = u;  gfx_current_uv[1] = v; }
void gfx_texcoord2fv(const float* uv)       { gfx_current_uv[0] = uv[0];  gfx_current_uv[1] = uv[1]; }

void gfx_color4ub(unsigned char r, unsigned char g, unsigned char b, unsigned char a)
{
    gfx_current_rgba[0] = r;  gfx_current_rgba[1] = g;  gfx_current_rgba[2] = b;  gfx_current_rgba[3] = a;
}
void gfx_color3ubv(const unsigned char* rgb)   { gfx_color4ub(rgb[0], rgb[1], rgb[2], 255); }
void gfx_color4ubv(const unsigned char* rgba)  { gfx_color4ub(rgba[0], rgba[1], rgba[2], rgba[3]); }

static unsigned char gfx_float_to_byte(float value)
{
    if(value <= 0.0f) return 0;
    if(value >= 1.0f) return 255;
    return (unsigned char) (value * 255.0f + 0.5f);
}
void gfx_color4f(float r, float g, float b, float a)
{
    gfx_color4ub(gfx_float_to_byte(r), gfx_float_to_byte(g), gfx_float_to_byte(b), gfx_float_to_byte(a));
}

//-----------------------------------------------------------------------------------------------
// Shader state.  Each change draws what was collected with the old state first...
#define gfx_change(CONDITION)  if(CONDITION) { gfx_flush();  gfx_uniforms_dirty = TRUE; } else return

void gfx_texture(unsigned char on)
{
    // Per vertex, so it's only remembered until the next gfx_begin...
    gfx_textured = (on != 0);
}

void gfx_bind_texture(unsigned int texture)
{
    // Bound when something textured is drawn with it (gfx_begin)...
    gfx_bound_texture = texture;
}

void gfx_upload_texture(unsigned int texture)
{
    // <ZZ> This function binds a texture right away, for glTexImage2D and glTexParameter...
    if(texture != gfx_gl_texture)
    {
        if(gfx_batch_textured) gfx_flush();
        glBindTexture(GL_TEXTURE_2D, texture);
        gfx_gl_texture = texture;
    }
    gfx_bound_texture = texture;
}

void gfx_delete_texture(unsigned int texture)
{
    // Draws what may still use it first, and forgets it is bound as GL does...
    if(texture == gfx_gl_texture)
    {
        if(gfx_batch_textured) gfx_flush();
        gfx_gl_texture = 0;
    }
    glDeleteTextures(1, &texture);
    if(texture == gfx_bound_texture) gfx_bound_texture = 0;
}

void gfx_flat(unsigned char on)
{
    on = (on != 0);
    gfx_change(on != gfx_flat_shading);
    gfx_flat_shading = on;
}

void gfx_alpha_test(unsigned char on)
{
    on = (on != 0);
    gfx_change(on != gfx_alpha_test_on);
    gfx_alpha_test_on = on;
}

void gfx_alpha_ref(float ref)
{
    gfx_change(ref != gfx_alpha_ref_value);
    gfx_alpha_ref_value = ref;
}

void gfx_fog(unsigned char on, const float* color, float start, float end)
{
    gfx_flush();
    gfx_uniforms_dirty = TRUE;
    gfx_fog_on = (on != 0);
    if(color) memcpy(gfx_fog_color, color, sizeof(gfx_fog_color));
    gfx_fog_start = start;
    gfx_fog_end = end;
}

void gfx_point_size(float size)
{
    gfx_change(size != gfx_point_size_value);
    gfx_point_size_value = size;
}

//-----------------------------------------------------------------------------------------------
static unsigned char gfx_invert(const float* m, float* out)
{
    // <ZZ> This function inverts a 4x4 matrix.  Returns FALSE if it can't...
    float inv[16], det;
    int i;

    inv[0] = m[5]*m[10]*m[15] - m[5]*m[11]*m[14] - m[9]*m[6]*m[15] + m[9]*m[7]*m[14] + m[13]*m[6]*m[11] - m[13]*m[7]*m[10];
    inv[4] = -m[4]*m[10]*m[15] + m[4]*m[11]*m[14] + m[8]*m[6]*m[15] - m[8]*m[7]*m[14] - m[12]*m[6]*m[11] + m[12]*m[7]*m[10];
    inv[8] = m[4]*m[9]*m[15] - m[4]*m[11]*m[13] - m[8]*m[5]*m[15] + m[8]*m[7]*m[13] + m[12]*m[5]*m[11] - m[12]*m[7]*m[9];
    inv[12] = -m[4]*m[9]*m[14] + m[4]*m[10]*m[13] + m[8]*m[5]*m[14] - m[8]*m[6]*m[13] - m[12]*m[5]*m[10] + m[12]*m[6]*m[9];
    inv[1] = -m[1]*m[10]*m[15] + m[1]*m[11]*m[14] + m[9]*m[2]*m[15] - m[9]*m[3]*m[14] - m[13]*m[2]*m[11] + m[13]*m[3]*m[10];
    inv[5] = m[0]*m[10]*m[15] - m[0]*m[11]*m[14] - m[8]*m[2]*m[15] + m[8]*m[3]*m[14] + m[12]*m[2]*m[11] - m[12]*m[3]*m[10];
    inv[9] = -m[0]*m[9]*m[15] + m[0]*m[11]*m[13] + m[8]*m[1]*m[15] - m[8]*m[3]*m[13] - m[12]*m[1]*m[11] + m[12]*m[3]*m[9];
    inv[13] = m[0]*m[9]*m[14] - m[0]*m[10]*m[13] - m[8]*m[1]*m[14] + m[8]*m[2]*m[13] + m[12]*m[1]*m[10] - m[12]*m[2]*m[9];
    inv[2] = m[1]*m[6]*m[15] - m[1]*m[7]*m[14] - m[5]*m[2]*m[15] + m[5]*m[3]*m[14] + m[13]*m[2]*m[7] - m[13]*m[3]*m[6];
    inv[6] = -m[0]*m[6]*m[15] + m[0]*m[7]*m[14] + m[4]*m[2]*m[15] - m[4]*m[3]*m[14] - m[12]*m[2]*m[7] + m[12]*m[3]*m[6];
    inv[10] = m[0]*m[5]*m[15] - m[0]*m[7]*m[13] - m[4]*m[1]*m[15] + m[4]*m[3]*m[13] + m[12]*m[1]*m[7] - m[12]*m[3]*m[5];
    inv[14] = -m[0]*m[5]*m[14] + m[0]*m[6]*m[13] + m[4]*m[1]*m[14] - m[4]*m[2]*m[13] - m[12]*m[1]*m[6] + m[12]*m[2]*m[5];
    inv[3] = -m[1]*m[6]*m[11] + m[1]*m[7]*m[10] + m[5]*m[2]*m[11] - m[5]*m[3]*m[10] - m[9]*m[2]*m[7] + m[9]*m[3]*m[6];
    inv[7] = m[0]*m[6]*m[11] - m[0]*m[7]*m[10] - m[4]*m[2]*m[11] + m[4]*m[3]*m[10] + m[8]*m[2]*m[7] - m[8]*m[3]*m[6];
    inv[11] = -m[0]*m[5]*m[11] + m[0]*m[7]*m[9] + m[4]*m[1]*m[11] - m[4]*m[3]*m[9] - m[8]*m[1]*m[7] + m[8]*m[3]*m[5];
    inv[15] = m[0]*m[5]*m[10] - m[0]*m[6]*m[9] - m[4]*m[1]*m[10] + m[4]*m[2]*m[9] + m[8]*m[1]*m[6] - m[8]*m[2]*m[5];
    det = m[0]*inv[0] + m[1]*inv[4] + m[2]*inv[8] + m[3]*inv[12];
    if(det == 0.0f) return FALSE;
    det = 1.0f / det;
    for(i = 0; i < 16; i++) out[i] = inv[i] * det;
    return TRUE;
}

void gfx_clip_plane(unsigned char on, const double* equation)
{
    // <ZZ> This function turns the clip plane on or off.  Like glClipPlane, the plane is
    //      given in object space and kept in eye space, by the modelview matrix of now...
    float inverse[16];
    int i;

    gfx_flush();
    gfx_uniforms_dirty = TRUE;
    gfx_clip_on = (on != 0);
    if(gfx_clip_on && equation && gfx_invert(gfx_matrix(GFX_MODELVIEW), inverse))
    {
        // The plane as a row vector times the inverse modelview
        for(i = 0; i < 4; i++)
        {
            gfx_clip_eye[i] = (float) (equation[0]*inverse[i*4+0] + equation[1]*inverse[i*4+1] +
                                       equation[2]*inverse[i*4+2] + equation[3]*inverse[i*4+3]);
        }
    }
}

void gfx_depth_test(int func)
{
    // <ZZ> This function turns the depth test on with a comparison (GL_LEQUAL...), or off with 0...
    if(func == gfx_depth_func) return;
    gfx_flush();
    if(func == 0) glDisable(GL_DEPTH_TEST);
    else
    {
        if(gfx_depth_func <= 0) glEnable(GL_DEPTH_TEST);
        glDepthFunc(func);
    }
    gfx_depth_func = func;
}

void gfx_depth_write(unsigned char on)
{
    on = (on != 0);
    if(on == gfx_depth_mask) return;
    gfx_flush();
    glDepthMask(on ? GL_TRUE : GL_FALSE);
    gfx_depth_mask = on;
}

void gfx_cull(int front_face)
{
    // <ZZ> This function culls back faces, with GL_CW or GL_CCW front faces, or nothing with 0...
    if(front_face == gfx_cull_face) return;
    gfx_flush();
    if(front_face == 0) glDisable(GL_CULL_FACE);
    else
    {
        if(gfx_cull_face <= 0) glEnable(GL_CULL_FACE);
        glFrontFace(front_face);
    }
    gfx_cull_face = front_face;
}

void gfx_blend(int source, int dest)
{
    // <ZZ> This function sets the blend function, or turns blending off with source 0...
    if(source == gfx_blend_source && (source == 0 || dest == gfx_blend_dest)) return;
    gfx_flush();
    if(source == 0) glDisable(GL_BLEND);
    else
    {
        if(gfx_blend_source <= 0) glEnable(GL_BLEND);
        glBlendFunc(source, dest);
    }
    gfx_blend_source = source;
    gfx_blend_dest = dest;
}

void gfx_depth_range(float near_value, float far_value)
{
    // Per vertex, the shader does it...
    gfx_current_depth_range[0] = near_value;
    gfx_current_depth_range[1] = far_value;
}

//-----------------------------------------------------------------------------------------------
// The matrix stacks.  Matrices are column major, as in OpenGL, and each operation multiplies
// the current matrix on the right, as glMultMatrix does...
static void gfx_multiply(float* result, const float* a, const float* b)
{
    float out[16];
    int row, column;

    for(column = 0; column < 4; column++)
    {
        for(row = 0; row < 4; row++)
        {
            out[column*4+row] = a[0*4+row]*b[column*4+0] + a[1*4+row]*b[column*4+1] +
                                a[2*4+row]*b[column*4+2] + a[3*4+row]*b[column*4+3];
        }
    }
    memcpy(result, out, sizeof(out));
}

static void gfx_matrix_changed(void)
{
    // The modelview matrix is used as vertices come in, but the projection when drawing
    if(gfx_matrix_current == GFX_PROJECTION)
    {
        gfx_flush();
        gfx_uniforms_dirty = TRUE;
    }
}

void gfx_matrix_mode(int mode)
{
    gfx_matrix_current = (mode == GFX_PROJECTION) ? GFX_PROJECTION : GFX_MODELVIEW;
}

void gfx_load_identity(void)
{
    static const float identity[16] = {1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1};
    gfx_load_matrix(identity);
}

void gfx_load_matrix(const float* matrix)
{
    gfx_matrix_changed();
    memcpy(gfx_matrix(gfx_matrix_current), matrix, 16*sizeof(float));
}

void gfx_mult_matrix(const float* matrix)
{
    gfx_matrix_changed();
    gfx_multiply(gfx_matrix(gfx_matrix_current), gfx_matrix(gfx_matrix_current), matrix);
}

void gfx_push_matrix(void)
{
    int mode = gfx_matrix_current;
    if(gfx_stack_top[mode] + 1 >= GFX_STACK_DEPTH)
    {
        log_message("ERROR:  Matrix stack overflow");
        return;
    }
    memcpy(gfx_stack[mode][gfx_stack_top[mode]+1], gfx_stack[mode][gfx_stack_top[mode]], 16*sizeof(float));
    gfx_stack_top[mode]++;
}

void gfx_pop_matrix(void)
{
    int mode = gfx_matrix_current;
    if(gfx_stack_top[mode] == 0)
    {
        log_message("ERROR:  Matrix stack underflow");
        return;
    }
    gfx_matrix_changed();
    gfx_stack_top[mode]--;
}

void gfx_translate(float x, float y, float z)
{
    float m[16] = {1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1};
    m[12] = x;  m[13] = y;  m[14] = z;
    gfx_mult_matrix(m);
}

void gfx_scale(float x, float y, float z)
{
    float m[16] = {0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,1};
    m[0] = x;  m[5] = y;  m[10] = z;
    gfx_mult_matrix(m);
}

void gfx_rotate(float degrees, float x, float y, float z)
{
    float m[16] = {0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,1};
    float length = (float) sqrt(x*x + y*y + z*z);
    float angle = degrees * 3.14159265358979f / 180.0f;
    float c = (float) cos(angle), s = (float) sin(angle), t = 1.0f - c;

    if(length == 0.0f) return;
    x /= length;  y /= length;  z /= length;
    m[0] = x*x*t + c;    m[4] = x*y*t - z*s;  m[8] = x*z*t + y*s;
    m[1] = y*x*t + z*s;  m[5] = y*y*t + c;    m[9] = y*z*t - x*s;
    m[2] = x*z*t - y*s;  m[6] = y*z*t + x*s;  m[10] = z*z*t + c;
    gfx_mult_matrix(m);
}

void gfx_frustum(float left, float right, float bottom, float top, float near_value, float far_value)
{
    float m[16] = {0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,0};
    m[0] = 2.0f*near_value / (right-left);
    m[5] = 2.0f*near_value / (top-bottom);
    m[8] = (right+left) / (right-left);
    m[9] = (top+bottom) / (top-bottom);
    m[10] = -(far_value+near_value) / (far_value-near_value);
    m[11] = -1.0f;
    m[14] = -2.0f*far_value*near_value / (far_value-near_value);
    gfx_mult_matrix(m);
}

void gfx_ortho(float left, float right, float bottom, float top, float near_value, float far_value)
{
    float m[16] = {0,0,0,0, 0,0,0,0, 0,0,0,0, 0,0,0,1};
    m[0] = 2.0f / (right-left);
    m[5] = 2.0f / (top-bottom);
    m[10] = -2.0f / (far_value-near_value);
    m[12] = -(right+left) / (right-left);
    m[13] = -(top+bottom) / (top-bottom);
    m[14] = -(far_value+near_value) / (far_value-near_value);
    gfx_mult_matrix(m);
}

void gfx_get_matrix(int mode, float* matrix)
{
    memcpy(matrix, gfx_matrix(mode == GFX_PROJECTION ? GFX_PROJECTION : GFX_MODELVIEW), 16*sizeof(float));
}

//-----------------------------------------------------------------------------------------------
unsigned char gfx_project(float x, float y, float z, float* window_xyz)
{
    // <ZZ> This function finds where a point lands on the screen, in window pixels from the
    //      bottom left and depth from 0 to 1, with the current matrices and viewport.  Returns
    //      FALSE if the point is outside the view (GL feedback mode drops those)...
    float eye[4], clip[4];
    const float* m = gfx_matrix(GFX_MODELVIEW);
    const float* p = gfx_matrix(GFX_PROJECTION);
    GLint viewport[4];
    int i;

    for(i = 0; i < 4; i++) eye[i] = m[i]*x + m[4+i]*y + m[8+i]*z + m[12+i];
    for(i = 0; i < 4; i++) clip[i] = p[i]*eye[0] + p[4+i]*eye[1] + p[8+i]*eye[2] + p[12+i]*eye[3];
    if(clip[3] <= 0.0f) return FALSE;
    for(i = 0; i < 3; i++)
    {
        if(clip[i] < -clip[3] || clip[i] > clip[3]) return FALSE;
        clip[i] /= clip[3];
    }
    glGetIntegerv(GL_VIEWPORT, viewport);
    window_xyz[0] = viewport[0] + (clip[0] + 1.0f) * 0.5f * viewport[2];
    window_xyz[1] = viewport[1] + (clip[1] + 1.0f) * 0.5f * viewport[3];
    window_xyz[2] = gfx_current_depth_range[0] + (gfx_current_depth_range[1] - gfx_current_depth_range[0]) * (clip[2] + 1.0f) * 0.5f;
    return TRUE;
}
