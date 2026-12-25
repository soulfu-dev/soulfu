// gfx.h - The renderer: what OpenGL 1.x did for the game (immediate mode drawing, the matrix
// stacks, texturing, alpha test, fog, flat shading and a clip plane), on OpenGL 3.3 core or
// OpenGL ES 3.0 with shaders and vertex buffers.  See gfx.c.
#ifndef SOULFU_GFX_H
#define SOULFU_GFX_H

// What gfx_begin draws
#define GFX_POINTS          0
#define GFX_LINES           1
#define GFX_LINE_LOOP       2
#define GFX_TRIANGLES       3
#define GFX_TRIANGLE_STRIP  4
#define GFX_TRIANGLE_FAN    5
#define GFX_QUADS           6

// The matrix stacks
#define GFX_MODELVIEW       0
#define GFX_PROJECTION      1

unsigned char gfx_setup(void);
void gfx_flush(void);

// Immediate mode, as glBegin and friends: the color and texture position are kept for the
// vertices that follow, and each vertex is moved by the current modelview matrix...
void gfx_begin(int mode);
void gfx_end(void);
void gfx_vertex3f(float x, float y, float z);
void gfx_vertex3fv(const float* xyz);
void gfx_vertex2f(float x, float y);
void gfx_vertex2fv(const float* xy);
void gfx_texcoord2f(float u, float v);
void gfx_texcoord2fv(const float* uv);
void gfx_color4ub(unsigned char r, unsigned char g, unsigned char b, unsigned char a);
void gfx_color3ubv(const unsigned char* rgb);
void gfx_color4ubv(const unsigned char* rgba);
void gfx_color4f(float r, float g, float b, float a);

// State the shaders handle...
void gfx_texture(unsigned char on);
void gfx_bind_texture(unsigned int texture);
void gfx_upload_texture(unsigned int texture);
void gfx_delete_texture(unsigned int texture);
void gfx_flat(unsigned char on);
void gfx_alpha_test(unsigned char on);
void gfx_alpha_ref(float ref);
void gfx_fog(unsigned char on, const float* color, float start, float end);
void gfx_clip_plane(unsigned char on, const double* equation);
void gfx_point_size(float size);
void gfx_depth_range(float near_value, float far_value);
void gfx_depth_test(int func);
void gfx_depth_write(unsigned char on);
void gfx_cull(int front_face);
void gfx_blend(int source, int dest);

// The matrix stacks, as glMatrixMode and friends...
void gfx_matrix_mode(int mode);
void gfx_load_identity(void);
void gfx_load_matrix(const float* matrix);
void gfx_mult_matrix(const float* matrix);
void gfx_push_matrix(void);
void gfx_pop_matrix(void);
void gfx_translate(float x, float y, float z);
void gfx_scale(float x, float y, float z);
void gfx_rotate(float degrees, float x, float y, float z);
void gfx_frustum(float left, float right, float bottom, float top, float near_value, float far_value);
void gfx_ortho(float left, float right, float bottom, float top, float near_value, float far_value);
void gfx_get_matrix(int mode, float* matrix);
unsigned char gfx_project(float x, float y, float z, float* window_xyz);

#endif
