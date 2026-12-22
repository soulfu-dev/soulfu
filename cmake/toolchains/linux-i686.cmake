# Build 32-bit x86 Linux binaries on an x86_64 machine with multilib GCC and
# the i386 development packages (Debian: dpkg --add-architecture i386).
#   cmake -B build-i386 -DCMAKE_TOOLCHAIN_FILE=cmake/toolchains/linux-i686.cmake

set(CMAKE_SYSTEM_NAME Linux)
set(CMAKE_SYSTEM_PROCESSOR i686)

set(CMAKE_C_FLAGS_INIT "-m32")
set(CMAKE_CXX_FLAGS_INIT "-m32")
set(CMAKE_EXE_LINKER_FLAGS_INIT "-m32")
set(CMAKE_SHARED_LINKER_FLAGS_INIT "-m32")

# Debian's multiarch locations for the i386 libraries and their .pc files.
set(CMAKE_LIBRARY_ARCHITECTURE i386-linux-gnu)
set(ENV{PKG_CONFIG_LIBDIR} "/usr/lib/i386-linux-gnu/pkgconfig:/usr/share/pkgconfig")
