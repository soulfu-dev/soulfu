// display.h - what other files use from display.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_DISPLAY_H
#define SOULFU_DISPLAY_H

#define ZNEAR 0.625f                     // The near frustum plane
#define FADE_OUT            4           //
#define FADE_TYPE_FULL      3           // Fullscreen fade
extern unsigned char display_full_screen;
extern signed short screen_shake_timer;
extern float screen_shake_amount;
extern float screen_frustum_x;
extern float screen_frustum_y;
extern SDL_Window *main_window;
extern unsigned char line_mode;
extern float rotate_camera_matrix[16];
extern float window_camera_matrix[16];
extern float onscreen_matrix[16];
extern float rotate_enviro_matrix[6];
extern unsigned short camera_rotation_xy[2];
extern int camera_rotation_add_xy[2];
extern float camera_distance;
extern float camera_to_distance;
extern float camera_xyz[3];
extern float camera_fore_xyz[3];
extern float camera_side_xyz[3];
extern float map_side_xy[2];
extern float target_xyz[3];
extern unsigned int texture_ascii;
extern unsigned int texture_ascii_ptr;
extern unsigned int texture_booktxt;
extern unsigned int texture_winalt;
extern unsigned int texture_petrify;
extern unsigned int texture_armor;
extern unsigned int texture_armorst;
extern unsigned int texture_automap_stair;
extern unsigned int texture_automap_town;
extern unsigned int texture_automap_boss;
extern unsigned int texture_automap_virtue;
#define ONE_OVER_255 0.003921568627450980392156862745098f
#define display_clear_buffers()     { gfx_flush();  glClearColor(color_temp[0]*ONE_OVER_255, color_temp[1]*ONE_OVER_255, color_temp[2]*ONE_OVER_255, 1.0);  if(volumetric_shadows_on) { glClearStencil(8);  glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT | GL_STENCIL_BUFFER_BIT); } else { glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT); } }
#define display_swap()              { gfx_flush();  SDL_GL_SwapWindow(main_window); }
#define display_viewport(x, y, w, h) { gfx_flush();  glViewport(x, y, w, h); }
#define display_zbuffer_on()        { gfx_flush();  glEnable(GL_DEPTH_TEST);  glDepthMask(TRUE);  glDepthFunc(GL_LEQUAL); }
#define display_zbuffer_off()       { gfx_flush();  glDisable(GL_DEPTH_TEST); glDepthMask(FALSE); }
#define display_zbuffer_write_on()  { gfx_flush();  glDepthMask(TRUE); }
#define display_zbuffer_write_off() { gfx_flush();  glDepthMask(FALSE); }
#define display_cull_on()           { gfx_flush();  glEnable(GL_CULL_FACE); glFrontFace(GL_CW); }
#define display_cull_off()          { gfx_flush();  glDisable(GL_CULL_FACE); }
#define display_cull_frontface()    { gfx_flush();  glEnable(GL_CULL_FACE); glFrontFace(GL_CCW); }
#define display_shade_on()          { gfx_flat(FALSE); }
#define display_shade_off()         { gfx_flat(TRUE); }
#define display_paperdoll_on()      { gfx_alpha_test(TRUE); }
#define display_paperdoll_off()     { gfx_alpha_test(FALSE); }
#define display_blend_trans()       { gfx_flush();  glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA); }
#define display_blend_light()       { gfx_flush();  glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE); }
#define display_blend_off()         { gfx_flush();  glDisable(GL_BLEND); }
#define display_depth_scene()       { gfx_depth_range(0.5005f, 1.0f); }
#ifdef DEVTOOL
    #define display_depth_layer(LAYER)  { };
#endif
#ifdef DEVTOOL
#else
    #define display_depth_layer(LAYER)  { gfx_depth_range(0.5006f - (LAYER*0.0002f), 1.0f); }
#endif
#define display_depth_overlay(DEPTH) { gfx_depth_range(e, e+(0.5/((float)MAX_WINDOW))); }
#define display_texture_on()        { gfx_texture(TRUE); }
#define display_texture_off()       { gfx_texture(FALSE); }
#define display_pick_texture(X)     { gfx_bind_texture(X); }
#define display_start_strip()       { gfx_begin(GFX_TRIANGLE_STRIP); }
#define display_start_fan()         { gfx_begin(GFX_TRIANGLE_FAN); }
#define display_color(PTR)          { gfx_color3ubv(PTR); }
#define display_texpos(PTR)         { gfx_texcoord2fv(PTR); }
#define display_vertex(PTR)         { gfx_vertex3fv(PTR); }
#define display_point(PTR)          { gfx_vertex2fv(PTR); }
#define display_end()               { gfx_end(); }
#define display_draw_on()           { gfx_flush();  glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_TRUE); }
#define display_draw_off()          { gfx_flush();  glColorMask(GL_FALSE, GL_FALSE, GL_FALSE, GL_FALSE); }
#define display_stencilbuffer_on()  { gfx_flush();  glEnable(GL_STENCIL_TEST); glStencilMask(255); }
#define display_stencilbuffer_off() { gfx_flush();  glDisable(GL_STENCIL_TEST); }
#define display_stencilbuffer_back() { gfx_flush();  glStencilOp(GL_KEEP, GL_KEEP, GL_INCR); glStencilFunc(GL_ALWAYS, 0, 255); }  // For drawing backfaces of volumetric shadows...  Increment stencil buffer...
#define display_stencilbuffer_front() { gfx_flush();  glStencilOp(GL_KEEP, GL_KEEP, GL_DECR); glStencilFunc(GL_ALWAYS, 0, 255);  } // For drawing frontfaces of volumetric shadows...  Decrement stencil buffer...
#define display_stencilbuffer_shadow(BIAS) { gfx_flush();  glStencilOp(GL_KEEP, GL_KEEP, GL_KEEP); glStencilFunc(GL_NOTEQUAL,  BIAS, 255);  } // For drawing final shadow over entire screen...  Only passes if stencil buffer equals BIAS...
#define display_start_line()        { gfx_begin(GFX_LINES); }
#define display_start_line_loop()   { gfx_begin(GFX_LINE_LOOP); }
#define display_vertex_xy(X, Y)     { gfx_vertex2f(X, Y); }
#define display_vertex_xyz(X, Y, Z) { gfx_vertex3f(X, Y, Z); }
#define display_texpos_xy(X, Y)     { gfx_texcoord2f(X, Y); }
#define display_color_alpha(PTR)    { gfx_color4ubv(PTR); }
#ifdef DEVTOOL
void display_export_tga(unsigned char* filename, unsigned char* data_start, unsigned short x_size, unsigned short y_size, signed char bytes_per_pixel);
#endif
void display_slider(float x, float y, unsigned char w, unsigned char h, float scale, float position);
#define display_highlight(x, y, xr, yb)                                     \
{                                                                           \
    display_texture_off();                                                  \
    display_color_alpha(white);                                             \
    display_start_fan();                                                    \
        display_vertex_xy(x, y);                                            \
        display_vertex_xy(xr, y);                                           \
        display_vertex_xy(xr, yb);                                          \
        display_vertex_xy(x, yb);                                           \
    display_end();                                                          \
    display_texture_on();                                                   \
}
void display_window(float x, float y, float w, float h, float scale, unsigned short side_mask);
#define display_image(tlx, tly, brx, bry, image_number)             \
{                                                                   \
    display_pick_texture(image_number);                             \
    display_start_fan();                                            \
      display_texpos_xy(0, 0);  display_vertex_xy(tlx, tly);        \
      display_texpos_xy(1, 0);  display_vertex_xy(brx, tly);        \
      display_texpos_xy(1, 1);  display_vertex_xy(brx, bry);        \
      display_texpos_xy(0, 1);  display_vertex_xy(tlx, bry);        \
    display_end();                                                  \
}
void display_mouse_text_box(float tlx, float tly, float brx, float bry, unsigned int image_number);
#ifdef DEVTOOL
void display_marker(unsigned char* color, float x, float y, float z, float scale);
void display_crosshairs(unsigned char* color, float x, float y, float scale);
void display_riser_marker(unsigned char* color, float x, float y, float z, float scale);
void display_2d_marker(unsigned char* color, float x, float y, float scale);
void display_solid_marker(unsigned char* color, float x, float y, float z, float scale);
#endif
void display_font(unsigned char ascii, float x, float y, float scale);
void display_kanji(unsigned short kanji, float x, float y, float scale_x, float scale_y);
void display_book_page(unsigned char* page_start, float x_start, float y_start, float* offsets_xy, float scale, int num_columns, int num_rows, signed char draw_back_page, unsigned char page_number);
void display_string(unsigned char* ascii_string, float x, float y, float scale);
void display_mini_list(char* options, float x, float y, unsigned char w, unsigned char h, float scale, unsigned short value);
void display_input(char* current_text, float x, float y, signed char w, float scale, signed char current_position);
void display_emacs(float x, float y, int w, int h, unsigned char curx, unsigned char cury, unsigned char scrollx, unsigned short scrolly, unsigned char* text, float scale);
void display_unload_all_textures(void);
void display_load_all_textures(void);
signed char display_setup(unsigned short size_x, unsigned short size_y, unsigned char color_depth, unsigned char z_depth, unsigned char full_screen);
void display_start_fade(unsigned char type, signed char direction, float x, float y, unsigned char* color);
void display_fade(void);
void display_camera_position(unsigned short times_to_slog, float frames, float slog_weight, float slog_z_weight);
void display_look_at(float* lilcam_xyz, float* liltarg_xyz);
void display_kanji_setup(void);

#endif
