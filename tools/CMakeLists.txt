# Data tools that run on the build machine: the script compiler (ssc), the
# data packer (sdp) and the language converter (slc), plus the optional model
# converter (s3mc) and bytecode analyser (sbca).
#
# The main project adds this directory directly for native builds. For cross
# builds it configures it as a separate project with the build machine's
# compiler (see cmake/HostTools.cmake).

cmake_minimum_required(VERSION 3.21)
project(SoulFuTools LANGUAGES C)

set(SOULFU_ROOT "${CMAKE_CURRENT_LIST_DIR}/..")

foreach(tool ssc sdp slc)
    if(NOT EXISTS "${SOULFU_ROOT}/${tool}/main.c")
        message(FATAL_ERROR
            "The ${tool} submodule is missing. Run:\n"
            "  git submodule update --init ssc sdp slc")
    endif()
endforeach()

add_executable(ssc
    "${SOULFU_ROOT}/ssc/main.c"
    "${SOULFU_ROOT}/ssc/buffer.c"
    "${SOULFU_ROOT}/ssc/soulfu_script.c")
add_executable(sdp "${SOULFU_ROOT}/sdp/main.c")
add_executable(slc "${SOULFU_ROOT}/slc/main.c")
set(SOULFU_TOOLS ssc sdp slc)

option(SOULFU_EXTRA_TOOLS "Also build s3mc and sbca when their submodules are present" OFF)
if(SOULFU_EXTRA_TOOLS)
    if(EXISTS "${SOULFU_ROOT}/s3mc/main.c")
        add_executable(s3mc "${SOULFU_ROOT}/s3mc/main.c")
        if(UNIX)
            target_link_libraries(s3mc PRIVATE m)
        endif()
        list(APPEND SOULFU_TOOLS s3mc)
    endif()
    if(EXISTS "${SOULFU_ROOT}/sbca/main.c")
        add_executable(sbca "${SOULFU_ROOT}/sbca/main.c")
        list(APPEND SOULFU_TOOLS sbca)
    endif()
endif()

# Keep the tools together so cross builds can find them in one place.
set_target_properties(${SOULFU_TOOLS} PROPERTIES
    RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/tools")
