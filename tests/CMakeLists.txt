# Tests, run with ctest from the build directory (see tests/README.md).
#   ctest -L tools    script compiler, data tool and script memory tests
#   ctest -L smoke    headless game smoke tests (need xvfb-run)
#
# Cross builds get only the smoke tests, and only when CMAKE_CROSSCOMPILING_EMULATOR
# names a program that can run the game (the Windows presets use wine).

set(_emulator "")
if(CMAKE_CROSSCOMPILING)
    if(CMAKE_CROSSCOMPILING_EMULATOR)
        list(GET CMAKE_CROSSCOMPILING_EMULATOR 0 _emulator_program)
        find_program(SOULFU_EMULATOR_PATH "${_emulator_program}")
    endif()
    if(NOT SOULFU_EMULATOR_PATH)
        message(STATUS "Cross build without a usable CMAKE_CROSSCOMPILING_EMULATOR: tests are not added")
        return()
    endif()
    set(_emulator "${CMAKE_CROSSCOMPILING_EMULATOR}")
    list(JOIN _emulator " " _emulator)
endif()

set(_env
    "SOULFU_SSC=${SOULFU_SSC}"
    "SOULFU_SDP=${SOULFU_SDP}"
    "SOULFU_SLC=${SOULFU_SLC}"
    "SOULFU_DATAFILE=${SOULFU_DATAFILE}"
    "SOULFU_DATA_STAGE=${SOULFU_DATA_STAGE}"
    "SOULFU_BINARY=$<TARGET_FILE:soulfu>"
    "SOULFU_TEST_OUTPUT=${CMAKE_BINARY_DIR}/test-output")
if(SOULFU_SANITIZE)
    # Mesa and SDL keep some allocations until exit; leaks aren't checked yet.
    list(APPEND _env
        "ASAN_OPTIONS=detect_leaks=0:abort_on_error=1"
        "UBSAN_OPTIONS=print_stacktrace=1")
endif()
if(_emulator)
    # A Wine prefix of the build's own, so test runs don't touch ~/.wine.
    list(APPEND _env
        "SOULFU_EMULATOR=${_emulator}"
        "WINEPREFIX=${CMAKE_BINARY_DIR}/wineprefix"
        "WINEDEBUG=-all")
endif()

if(NOT CMAKE_CROSSCOMPILING)

add_test(NAME tools.scripts COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_scripts.sh")
add_test(NAME tools.data COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_datatools.sh")
add_executable(test_scriptmem test_scriptmem.c "${PROJECT_SOURCE_DIR}/source/scriptmem.c")
add_test(NAME tools.scriptmem COMMAND test_scriptmem)
add_executable(test_binding test_binding.c "${PROJECT_SOURCE_DIR}/source/binding.c")
target_link_libraries(test_binding PRIVATE soulfu_deps)
add_test(NAME tools.binding COMMAND test_binding)
set_tests_properties(tools.scripts tools.data tools.scriptmem tools.binding PROPERTIES
    LABELS tools
    ENVIRONMENT "${_env}"
    TIMEOUT 300)
endif()

# The network transport, host and clients in one process over 127.0.0.1. Cross
# builds run it under the emulator too (Wine: ENet's Windows sockets code).
add_executable(test_net test_net.c "${PROJECT_SOURCE_DIR}/source/net.c")
target_link_libraries(test_net PRIVATE soulfu_enet)
if(MINGW)
    target_link_options(test_net PRIVATE -static-libgcc)
endif()
if(SOULFU_SANITIZE)
    target_compile_options(test_net PRIVATE ${_sanitize})
    target_link_options(test_net PRIVATE ${_sanitize})
endif()
add_test(NAME net.transport COMMAND test_net)
set_tests_properties(net.transport PROPERTIES
    LABELS net
    ENVIRONMENT "${_env}"
    TIMEOUT 120)

# The transport over a bad connection: a relay (badlink.c) loses, delays and reorders
# packets.  The scripts below use the program as a relay between two games too, and to
# send garbage to one.
add_executable(test_badlink test_badlink.c badlink.c "${PROJECT_SOURCE_DIR}/source/net.c")
target_link_libraries(test_badlink PRIVATE soulfu_enet)
if(MINGW)
    target_link_options(test_badlink PRIVATE -static-libgcc)
endif()
if(SOULFU_SANITIZE)
    target_compile_options(test_badlink PRIVATE ${_sanitize})
    target_link_options(test_badlink PRIVATE ${_sanitize})
endif()
add_test(NAME net.badlink COMMAND test_badlink)
set_tests_properties(net.badlink PROPERTIES
    LABELS net
    ENVIRONMENT "${_env}"
    TIMEOUT 180)

# Opening the router's port (source/portmap.c), with a fake router.  net.menu uses
# the program as a router too.
add_executable(test_portmap test_portmap.c "${PROJECT_SOURCE_DIR}/source/portmap.c")
target_link_libraries(test_portmap PRIVATE soulfu_enet)
if(WIN32)
    target_link_libraries(test_portmap PRIVATE iphlpapi)
endif()
if(MINGW)
    target_link_options(test_portmap PRIVATE -static-libgcc)
endif()
if(SOULFU_SANITIZE)
    target_compile_options(test_portmap PRIVATE ${_sanitize})
    target_link_options(test_portmap PRIVATE ${_sanitize})
endif()
add_test(NAME net.portmap COMMAND test_portmap)
set_tests_properties(net.portmap PROPERTIES
    LABELS net
    ENVIRONMENT "${_env}"
    TIMEOUT 120)

# The snapshots the host sends (source/netsnap.c), over a link that loses some.
add_executable(test_netsnap test_netsnap.c "${PROJECT_SOURCE_DIR}/source/netsnap.c")
if(MINGW)
    target_link_options(test_netsnap PRIVATE -static-libgcc)
endif()
if(SOULFU_SANITIZE)
    target_compile_options(test_netsnap PRIVATE ${_sanitize})
    target_link_options(test_netsnap PRIVATE ${_sanitize})
endif()
add_test(NAME net.snapshots COMMAND test_netsnap)
set_tests_properties(net.snapshots PROPERTIES
    LABELS net
    ENVIRONMENT "${_env}"
    TIMEOUT 120)

find_program(XVFB_RUN xvfb-run)
file(GLOB _smoke_scripts CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/smoke/*.txt")
foreach(script IN LISTS _smoke_scripts)
    get_filename_component(name "${script}" NAME_WE)
    # "#requires devtool" scripts use test commands that only DEVTOOL builds have.
    file(STRINGS "${script}" _requires REGEX "^#requires devtool")
    if(_requires AND NOT SOULFU_DEVTOOL)
        continue()
    endif()
    add_test(NAME smoke.${name} COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_smoke.sh" "${name}")
    set_tests_properties(smoke.${name} PROPERTIES
        LABELS smoke
        ENVIRONMENT "${_env}"
        TIMEOUT 900)
    if(NOT XVFB_RUN AND NOT "$ENV{SOULFU_TEST_DISPLAY}" STREQUAL "host")
        set_tests_properties(smoke.${name} PROPERTIES DISABLED TRUE)
    endif()
endforeach()
foreach(name touch-camera controls)
    string(REPLACE "-" "_" _script "${name}")
    add_test(NAME smoke.${name} COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_${_script}.sh")
    set_tests_properties(smoke.${name} PROPERTIES
        LABELS smoke
        ENVIRONMENT "${_env}"
        TIMEOUT 900)
    if(NOT XVFB_RUN AND NOT "$ENV{SOULFU_TEST_DISPLAY}" STREQUAL "host")
        set_tests_properties(smoke.${name} PROPERTIES DISABLED TRUE)
    endif()
endforeach()
# The scripts with two or more copies of the game.  net.poor and net.awful are net.game
# over a bad connection, with how often and for how many ms the client may stand still.
set(_net_game_args "")
set(_net_poor_args poor "100 40 5" 100 3000)
set(_net_awful_args awful "100 40 15" 200 9000)
set(_net_scripts game poor awful join menu outage giveup slow respawn party three garbage)
if(_emulator)
    # Under Wine the games may be drawn by the processor, and four at once are too slow then.
    list(REMOVE_ITEM _net_scripts three)
endif()
foreach(name IN LISTS _net_scripts)
    set(_script "${name}")
    if(name MATCHES "^(poor|awful)$")
        set(_script game)
    endif()
    add_test(NAME net.${name} COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_net_${_script}.sh" ${_net_${name}_args})
    set_tests_properties(net.${name} PROPERTIES
        LABELS net
        ENVIRONMENT "${_env}"
        TIMEOUT 900)
    set_property(TEST net.${name} APPEND PROPERTY
        ENVIRONMENT "SOULFU_FAKE_ROUTER=$<TARGET_FILE:test_portmap>;SOULFU_BADLINK=$<TARGET_FILE:test_badlink>")
    if(NOT XVFB_RUN AND NOT "$ENV{SOULFU_TEST_DISPLAY}" STREQUAL "host")
        set_tests_properties(net.${name} PROPERTIES DISABLED TRUE)
    endif()
endforeach()
if(NOT XVFB_RUN)
    message(STATUS "xvfb-run not found: smoke tests are disabled (install xvfb)")
endif()
