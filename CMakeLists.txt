cmake_minimum_required(VERSION 3.21)
project(SoulFu
    DESCRIPTION "A 3D action role-playing hack and slash dungeon crawler made by Aaron Bishop"
    HOMEPAGE_URL "https://github.com/szymor/soulfu"
    LANGUAGES C)

include(GNUInstallDirs)
list(APPEND CMAKE_MODULE_PATH "${PROJECT_SOURCE_DIR}/cmake")

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build type" FORCE)
endif()

# Version used for packages: set SOULFU_VERSION, or it comes from git: the commit's date,
# the number of commits and the commit, like 2026.12.28+258.gb873bf8.  The CI workflows and
# android/app/build.gradle make the same one.
set(SOULFU_VERSION "" CACHE STRING "Version for packages (default: from git)")
if(NOT SOULFU_VERSION)
    execute_process(
        COMMAND git rev-list --count HEAD
        WORKING_DIRECTORY "${PROJECT_SOURCE_DIR}"
        OUTPUT_VARIABLE _count OUTPUT_STRIP_TRAILING_WHITESPACE ERROR_QUIET)
    execute_process(
        COMMAND git log -1 --abbrev=7 --date=format:%Y.%m.%d "--format=%cd+${_count}.g%h"
        WORKING_DIRECTORY "${PROJECT_SOURCE_DIR}"
        OUTPUT_VARIABLE _version OUTPUT_STRIP_TRAILING_WHITESPACE ERROR_QUIET)
    if(NOT _version)
        set(_version "0.0.0")
    endif()
    set(SOULFU_VERSION_EFFECTIVE "${_version}")
else()
    set(SOULFU_VERSION_EFFECTIVE "${SOULFU_VERSION}")
endif()
message(STATUS "SoulFu version: ${SOULFU_VERSION_EFFECTIVE}")

option(SOULFU_DEVTOOL "Build the in-game development tools (DEVTOOL)" OFF)
option(SOULFU_SANITIZE "Build with AddressSanitizer and UndefinedBehaviorSanitizer" OFF)
option(SOULFU_TESTS "Add the tests to CTest" ON)
option(SOULFU_BUILD_GAME "Build the game; OFF builds only the data tools and datafile.sdf (used by the Android build)" ON)

# --- Data tools and datafile.sdf ---------------------------------------------

include(cmake/HostTools.cmake)

file(GLOB SOULFU_DATA_FILES CONFIGURE_DEPENDS
    "${PROJECT_SOURCE_DIR}/datadir/*"
    "${PROJECT_SOURCE_DIR}/language/*.txt"
    "${PROJECT_SOURCE_DIR}/language/books/*.txt"
    "${PROJECT_SOURCE_DIR}/language/books/*/*.txt")
list(FILTER SOULFU_DATA_FILES EXCLUDE REGEX "\\.(RUN|LAN)$")

set(SOULFU_DATAFILE "${CMAKE_BINARY_DIR}/datafile.sdf")
set(SOULFU_DATA_STAGE "${CMAKE_BINARY_DIR}/data")
add_custom_command(
    OUTPUT "${SOULFU_DATAFILE}"
    COMMAND "${CMAKE_COMMAND}"
        "-DSSC=${SOULFU_SSC}" "-DSDP=${SOULFU_SDP}" "-DSLC=${SOULFU_SLC}"
        "-DDATADIR=${PROJECT_SOURCE_DIR}/datadir"
        "-DLANGDIR=${PROJECT_SOURCE_DIR}/language"
        "-DSTAGE=${SOULFU_DATA_STAGE}"
        "-DOUTPUT=${SOULFU_DATAFILE}"
        -P "${PROJECT_SOURCE_DIR}/cmake/PackData.cmake"
    DEPENDS ${SOULFU_DATA_FILES} ${SOULFU_TOOL_FILES} "${PROJECT_SOURCE_DIR}/cmake/PackData.cmake"
    COMMENT "Building datafile.sdf"
    VERBATIM)
add_custom_target(data ALL DEPENDS "${SOULFU_DATAFILE}")
add_dependencies(data soulfu_host_tools)

if(NOT SOULFU_BUILD_GAME)
    message(STATUS "SOULFU_BUILD_GAME is OFF: building only the data tools and datafile.sdf")
    return()
endif()

# --- The game -----------------------------------------------------------------

include(cmake/Dependencies.cmake)

include("${PROJECT_SOURCE_DIR}/source/sources.cmake")
add_executable(soulfu ${SOULFU_GAME_SOURCES})
target_include_directories(soulfu PRIVATE "${PROJECT_SOURCE_DIR}/source")
add_subdirectory(script)
add_subdirectory(thirdparty/enet)
target_link_libraries(soulfu PRIVATE soulfu_script soulfu_enet soulfu_deps)

if(CMAKE_C_COMPILER_ID MATCHES "GNU|Clang")
    # The code reads binary data through pointer casts everywhere and relies on
    # signed overflow wrapping, so keep optimised builds from assuming otherwise.
    target_compile_options(soulfu PRIVATE -fno-strict-aliasing -fwrapv)
endif()

if(SOULFU_DEVTOOL)
    target_compile_definitions(soulfu PRIVATE DEVTOOL)
endif()

if(SOULFU_SANITIZE)
    # Misaligned access and shifts of negative numbers are everywhere in the old
    # code and harmless with GCC and Clang, so those two checks are off for now.
    set(_sanitize -fsanitize=address,undefined,float-cast-overflow -fno-sanitize=alignment,shift-base -fno-omit-frame-pointer)
    target_compile_options(soulfu PRIVATE ${_sanitize})
    target_compile_options(soulfu_script PRIVATE ${_sanitize})
    target_link_options(soulfu PRIVATE ${_sanitize})
endif()

if(WIN32)
    enable_language(RC)
    target_sources(soulfu PRIVATE "${PROJECT_SOURCE_DIR}/resource.rc")
    target_link_libraries(soulfu PRIVATE iphlpapi)     # portmap.c
    if(MINGW)
        target_link_options(soulfu PRIVATE -static-libgcc)
    endif()
    # Put the DLLs the game links against (SDL2.dll) next to it, so it also
    # runs from the build directory.
    add_custom_command(TARGET soulfu POST_BUILD
        COMMAND "${CMAKE_COMMAND}" -E copy_if_different
            $<TARGET_RUNTIME_DLLS:soulfu> $<TARGET_FILE_DIR:soulfu>
        COMMAND_EXPAND_LISTS
        VERBATIM)
endif()

# Installed (non-portable) Unix builds also look for the data at its install path.
if(UNIX AND NOT APPLE)
    target_compile_definitions(soulfu PRIVATE
        "SDF_PATH=\"${CMAKE_INSTALL_FULL_DATADIR}/soulfu/datafile.sdf\"")
endif()

include(cmake/Packaging.cmake)

if(SOULFU_TESTS)
    enable_testing()
    add_subdirectory(tests)
endif()
