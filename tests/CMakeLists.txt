# Tests, run with ctest from the build directory (see tests/README.md).
#   ctest -L tools    script compiler and data tool tests
#   ctest -L smoke    headless game smoke tests (need xvfb-run)

if(CMAKE_CROSSCOMPILING)
    message(STATUS "Cross build: tests are not added")
    return()
endif()

set(_env
    "SOULFU_SSC=$<TARGET_FILE:ssc>"
    "SOULFU_SDP=$<TARGET_FILE:sdp>"
    "SOULFU_SLC=$<TARGET_FILE:slc>"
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

add_test(NAME tools.scripts COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_scripts.sh")
add_test(NAME tools.data COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_datatools.sh")
set_tests_properties(tools.scripts tools.data PROPERTIES
    LABELS tools
    ENVIRONMENT "${_env}"
    TIMEOUT 300)

find_program(XVFB_RUN xvfb-run)
file(GLOB _smoke_scripts CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/smoke/*.txt")
foreach(script IN LISTS _smoke_scripts)
    get_filename_component(name "${script}" NAME_WE)
    add_test(NAME smoke.${name} COMMAND "${CMAKE_CURRENT_SOURCE_DIR}/test_smoke.sh" "${name}")
    set_tests_properties(smoke.${name} PROPERTIES
        LABELS smoke
        ENVIRONMENT "${_env}"
        TIMEOUT 900)
    if(NOT XVFB_RUN AND NOT "$ENV{SOULFU_TEST_DISPLAY}" STREQUAL "host")
        set_tests_properties(smoke.${name} PROPERTIES DISABLED TRUE)
    endif()
endforeach()
if(NOT XVFB_RUN)
    message(STATUS "xvfb-run not found: smoke tests are disabled (install xvfb)")
endif()
