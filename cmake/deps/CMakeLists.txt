# Builds the game's libraries from pinned, checksum-verified source releases
# and installs them into SOULFU_DEPS_PREFIX. cmake/Dependencies.cmake runs this
# project at configure time when SOULFU_DEPS=BUNDLED (used for Windows builds).
#
# SDL2 is a shared library (shipped as SDL2.dll next to the game); the others
# are static and linked into the game.

cmake_minimum_required(VERSION 3.21)
project(SoulFuDeps LANGUAGES NONE)
include(ExternalProject)

if(NOT SOULFU_DEPS_PREFIX)
    message(FATAL_ERROR "Set SOULFU_DEPS_PREFIX")
endif()

set(common_args
    -DCMAKE_BUILD_TYPE=Release
    -DCMAKE_INSTALL_PREFIX=${SOULFU_DEPS_PREFIX}
    -DCMAKE_PREFIX_PATH=${SOULFU_DEPS_PREFIX}
    -DCMAKE_FIND_ROOT_PATH=${SOULFU_DEPS_PREFIX}
    -DCMAKE_INSTALL_LIBDIR=lib
    -DCMAKE_POSITION_INDEPENDENT_CODE=ON
    -DCMAKE_POLICY_VERSION_MINIMUM=3.5)
if(CMAKE_TOOLCHAIN_FILE)
    list(APPEND common_args -DCMAKE_TOOLCHAIN_FILE=${CMAKE_TOOLCHAIN_FILE})
endif()

ExternalProject_Add(sdl2
    URL https://github.com/libsdl-org/SDL/releases/download/release-2.30.12/SDL2-2.30.12.tar.gz
    URL_HASH SHA256=ac356ea55e8b9dd0b2d1fa27da40ef7e238267ccf9324704850d5d47375b48ea
    DOWNLOAD_EXTRACT_TIMESTAMP TRUE
    CMAKE_ARGS ${common_args}
        -DSDL_SHARED=ON
        -DSDL_STATIC=OFF
        -DSDL_TEST=OFF)

ExternalProject_Add(ogg
    URL https://downloads.xiph.org/releases/ogg/libogg-1.3.6.tar.xz
    URL_HASH SHA256=5c8253428e181840cd20d41f3ca16557a9cc04bad4a3d04cce84808677fa1061
    DOWNLOAD_EXTRACT_TIMESTAMP TRUE
    CMAKE_ARGS ${common_args}
        -DBUILD_SHARED_LIBS=OFF
        -DBUILD_TESTING=OFF
        -DINSTALL_DOCS=OFF)

ExternalProject_Add(vorbis
    DEPENDS ogg
    URL https://downloads.xiph.org/releases/vorbis/libvorbis-1.3.7.tar.xz
    URL_HASH SHA256=b33cc4934322bcbf6efcbacf49e3ca01aadbea4114ec9589d1b1e9d20f72954b
    DOWNLOAD_EXTRACT_TIMESTAMP TRUE
    CMAKE_ARGS ${common_args}
        -DBUILD_SHARED_LIBS=OFF
        -DBUILD_TESTING=OFF)

ExternalProject_Add(jpeg
    URL https://github.com/libjpeg-turbo/libjpeg-turbo/releases/download/3.1.0/libjpeg-turbo-3.1.0.tar.gz
    URL_HASH SHA256=9564c72b1dfd1d6fe6274c5f95a8d989b59854575d4bbee44ade7bc17aa9bc93
    DOWNLOAD_EXTRACT_TIMESTAMP TRUE
    CMAKE_ARGS ${common_args}
        -DENABLE_SHARED=OFF
        -DENABLE_STATIC=ON
        -DWITH_TURBOJPEG=OFF
        -DWITH_SIMD=OFF)
