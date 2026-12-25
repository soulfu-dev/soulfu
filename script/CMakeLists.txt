# The shared script compiler (see src_compiler.h). This target is linked into the
# game; tools/CMakeLists.txt builds the same sources for the build machine (ssc).

add_library(soulfu_script STATIC
    src_compiler.c
    src_compiler.h
    src_format.h)
target_include_directories(soulfu_script PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}")
if(CMAKE_C_COMPILER_ID MATCHES "GNU|Clang")
    # Same assumptions as the game's code; the old code mixes char and unsigned char freely.
    target_compile_options(soulfu_script PRIVATE -fno-strict-aliasing -fwrapv -Wno-pointer-sign)
endif()
