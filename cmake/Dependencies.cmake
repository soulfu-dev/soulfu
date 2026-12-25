# Finds the game's libraries and defines the soulfu_deps interface target.
#
# SOULFU_DEPS=SYSTEM   use the libraries installed on the system (default)
# SOULFU_DEPS=BUNDLED  build pinned releases into the build directory at
#                      configure time (cmake/deps), then use those. This is how
#                      Windows builds get their libraries.

set(SOULFU_DEPS "SYSTEM" CACHE STRING "Where the libraries come from: SYSTEM or BUNDLED")
set_property(CACHE SOULFU_DEPS PROPERTY STRINGS SYSTEM BUNDLED)

if(SOULFU_DEPS STREQUAL "BUNDLED")
    set(SOULFU_DEPS_PREFIX "${CMAKE_BINARY_DIR}/deps" CACHE PATH "Install prefix of the bundled libraries")
    file(SHA256 "${PROJECT_SOURCE_DIR}/cmake/deps/CMakeLists.txt" _deps_hash)
    set(_deps_stamp "${SOULFU_DEPS_PREFIX}/.built-${_deps_hash}")
    if(NOT EXISTS "${_deps_stamp}")
        message(STATUS "Building bundled libraries into ${SOULFU_DEPS_PREFIX} (once; this takes a few minutes)")
        set(_deps_build "${CMAKE_BINARY_DIR}/deps-build")
        set(_args -DSOULFU_DEPS_PREFIX=${SOULFU_DEPS_PREFIX})
        if(CMAKE_TOOLCHAIN_FILE)
            list(APPEND _args -DCMAKE_TOOLCHAIN_FILE=${CMAKE_TOOLCHAIN_FILE})
        endif()
        execute_process(
            COMMAND "${CMAKE_COMMAND}" -S "${PROJECT_SOURCE_DIR}/cmake/deps" -B "${_deps_build}"
                -G "${CMAKE_GENERATOR}" ${_args}
            RESULT_VARIABLE _result)
        if(_result EQUAL 0)
            execute_process(
                COMMAND "${CMAKE_COMMAND}" --build "${_deps_build}" --parallel
                RESULT_VARIABLE _result)
        endif()
        if(NOT _result EQUAL 0)
            message(FATAL_ERROR "Building the bundled libraries failed")
        endif()
        file(TOUCH "${_deps_stamp}")
    endif()
    list(PREPEND CMAKE_PREFIX_PATH "${SOULFU_DEPS_PREFIX}")
    # Cross toolchains restrict searches to their root paths; add ours.
    list(PREPEND CMAKE_FIND_ROOT_PATH "${SOULFU_DEPS_PREFIX}")
    # Only look at the bundled .pc files, never the build machine's.
    set(ENV{PKG_CONFIG_LIBDIR} "${SOULFU_DEPS_PREFIX}/lib/pkgconfig:${SOULFU_DEPS_PREFIX}/share/pkgconfig")
    set(ENV{PKG_CONFIG_PATH} "")
    set(PKG_CONFIG_ARGN --static)
elseif(NOT SOULFU_DEPS STREQUAL "SYSTEM")
    message(FATAL_ERROR "SOULFU_DEPS must be SYSTEM or BUNDLED, not ${SOULFU_DEPS}")
endif()

find_package(PkgConfig REQUIRED)

# SDL2: prefer its CMake package, fall back to pkg-config.
find_package(SDL2 CONFIG QUIET)
if(TARGET SDL2::SDL2)
    set(_sdl2 SDL2::SDL2)
else()
    pkg_check_modules(SDL2 REQUIRED IMPORTED_TARGET sdl2)
    set(_sdl2 PkgConfig::SDL2)
endif()

# Link vorbis before ogg, which it uses.
pkg_check_modules(VORBIS REQUIRED IMPORTED_TARGET vorbis)
pkg_check_modules(OGG REQUIRED IMPORTED_TARGET ogg)

find_package(JPEG REQUIRED)

set(OpenGL_GL_PREFERENCE GLVND)
find_package(OpenGL REQUIRED)

add_library(soulfu_deps INTERFACE)
target_link_libraries(soulfu_deps INTERFACE
    ${_sdl2} PkgConfig::VORBIS PkgConfig::OGG JPEG::JPEG OpenGL::GL)
if(UNIX)
    target_link_libraries(soulfu_deps INTERFACE m)
endif()
