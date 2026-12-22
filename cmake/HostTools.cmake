# Defines SOULFU_SSC, SOULFU_SDP and SOULFU_SLC (paths to the data tools) and
# soulfu_host_tools (a target to depend on before running them).
#
# Native builds build the tools as part of this project. Cross builds can't run
# what the cross compiler produces, so they either use prebuilt tools from
# SOULFU_HOST_TOOLS_DIR or build tools/ as a separate project with the build
# machine's compiler.

set(SOULFU_HOST_TOOLS_DIR "" CACHE PATH
    "Directory with prebuilt ssc, sdp and slc for cross builds (empty: build them)")
set(SOULFU_HOST_C_COMPILER "cc" CACHE STRING
    "Build machine C compiler used for the data tools in cross builds")

if(NOT CMAKE_CROSSCOMPILING)
    add_subdirectory(tools)
    add_custom_target(soulfu_host_tools DEPENDS ssc sdp slc)
    set(SOULFU_SSC "$<TARGET_FILE:ssc>")
    set(SOULFU_SDP "$<TARGET_FILE:sdp>")
    set(SOULFU_SLC "$<TARGET_FILE:slc>")
    set(SOULFU_TOOL_FILES ssc sdp slc)
elseif(SOULFU_HOST_TOOLS_DIR)
    add_custom_target(soulfu_host_tools)
    set(SOULFU_SSC "${SOULFU_HOST_TOOLS_DIR}/ssc")
    set(SOULFU_SDP "${SOULFU_HOST_TOOLS_DIR}/sdp")
    set(SOULFU_SLC "${SOULFU_HOST_TOOLS_DIR}/slc")
    set(SOULFU_TOOL_FILES "${SOULFU_SSC}" "${SOULFU_SDP}" "${SOULFU_SLC}")
else()
    include(ExternalProject)
    set(_tools_dir "${CMAKE_BINARY_DIR}/host-tools/tools")
    ExternalProject_Add(soulfu_host_tools_build
        SOURCE_DIR "${PROJECT_SOURCE_DIR}/tools"
        BINARY_DIR "${CMAKE_BINARY_DIR}/host-tools"
        CMAKE_ARGS
            -DCMAKE_BUILD_TYPE=Release
            -DCMAKE_C_COMPILER=${SOULFU_HOST_C_COMPILER}
        INSTALL_COMMAND ""
        BUILD_ALWAYS TRUE
        BUILD_BYPRODUCTS "${_tools_dir}/ssc" "${_tools_dir}/sdp" "${_tools_dir}/slc")
    add_custom_target(soulfu_host_tools DEPENDS soulfu_host_tools_build)
    set(SOULFU_SSC "${_tools_dir}/ssc")
    set(SOULFU_SDP "${_tools_dir}/sdp")
    set(SOULFU_SLC "${_tools_dir}/slc")
    set(SOULFU_TOOL_FILES soulfu_host_tools_build)
endif()
