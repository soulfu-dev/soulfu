# ENet 1.3.18 (https://github.com/lsalzman/enet, tag v1.3.18, commit 2662c0d),
# MIT licence (LICENSE). Only the sources and headers are copied here, with one
# change marked SoulFu (how long it waits to send a lost packet again); this file replaces ENet's own build. Used by the desktop build and the Android
# build (android/app/src/main/cpp/CMakeLists.txt) alike.
add_library(soulfu_enet STATIC
    callbacks.c compress.c host.c list.c packet.c peer.c protocol.c unix.c win32.c)
target_include_directories(soulfu_enet PUBLIC "${CMAKE_CURRENT_SOURCE_DIR}/include")
set_target_properties(soulfu_enet PROPERTIES POSITION_INDEPENDENT_CODE ON)

if(WIN32)
    target_link_libraries(soulfu_enet PUBLIC ws2_32 winmm)
else()
    # Every platform we build for (Linux, Android, macOS) has these; ENet's own
    # build checks for them one by one. The *_r resolver functions are left out,
    # so it uses getaddrinfo/getnameinfo.
    target_compile_definitions(soulfu_enet PRIVATE
        HAS_FCNTL=1 HAS_POLL=1 HAS_GETADDRINFO=1 HAS_GETNAMEINFO=1
        HAS_INET_PTON=1 HAS_INET_NTOP=1 HAS_MSGHDR_FLAGS=1 HAS_SOCKLEN_T=1)
endif()

if(CMAKE_C_COMPILER_ID MATCHES "GNU|Clang")
    # Third-party code: don't flood the build with its warnings.
    target_compile_options(soulfu_enet PRIVATE -w)
endif()
