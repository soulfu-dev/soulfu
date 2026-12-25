# Install rules and CPack packages.
#
# Unix: FHS layout under CMAKE_INSTALL_PREFIX (bin/, share/soulfu/datafile.sdf,
#       desktop file, icons, docs). The game also finds the data relative to
#       itself, so the tarball works wherever it's unpacked. Debian packages put
#       the game in /usr/games (configure with -DCMAKE_INSTALL_BINDIR=games).
# Windows: everything in one directory, as the installer and the portable zip
#       expect.
#
# Packages: `cpack` in the build directory, or `cmake --build . --target package`.
#   Linux:   DEB and TGZ
#   Windows: NSIS installer and ZIP

set(_root "${PROJECT_SOURCE_DIR}")

if(WIN32)
    set(_bindir .)
    set(_datadir .)
    set(_docdir .)
else()
    set(_bindir "${CMAKE_INSTALL_BINDIR}")
    set(_datadir "${CMAKE_INSTALL_DATADIR}/soulfu")
    set(_docdir "${CMAKE_INSTALL_DATAROOTDIR}/doc/soulfu")
endif()

install(TARGETS soulfu RUNTIME DESTINATION "${_bindir}")
install(FILES "${SOULFU_DATAFILE}" DESTINATION "${_datadir}")
install(FILES "${_root}/Manual.htm" "${_root}/soulfu.jpg" DESTINATION "${_docdir}")
# ENet is built into the game; its MIT licence asks for its notice to come along.
install(FILES "${_root}/thirdparty/enet/LICENSE" DESTINATION "${_docdir}" RENAME enet-license.txt)

if(WIN32)
    install(FILES "${_root}/Chest.ico" "${_root}/packaging/license.txt" DESTINATION .)
    if(TARGET SDL2::SDL2)
        install(IMPORTED_RUNTIME_ARTIFACTS SDL2::SDL2 DESTINATION .)
    endif()
elseif(NOT APPLE)
    install(FILES "${_root}/packaging/soulfu.desktop"
        DESTINATION "${CMAKE_INSTALL_DATAROOTDIR}/applications")
    foreach(size 16 24 32 48 64 96 128)
        install(FILES "${_root}/packaging/icons/hicolor/${size}x${size}/apps/soulfu.png"
            DESTINATION "${CMAKE_INSTALL_DATAROOTDIR}/icons/hicolor/${size}x${size}/apps")
    endforeach()
endif()

# --- CPack --------------------------------------------------------------------

if(CMAKE_SYSTEM_PROCESSOR MATCHES "^(x86_64|AMD64|amd64|i[3-6]86|x86)$")
    if(CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(_arch amd64)
        set(_win_arch win64)
    else()
        set(_arch i386)
        set(_win_arch win32)
    endif()
elseif(CMAKE_SYSTEM_PROCESSOR MATCHES "^(aarch64|arm64|ARM64)$")
    set(_arch arm64)
    set(_win_arch winarm64)
else()
    string(TOLOWER "${CMAKE_SYSTEM_PROCESSOR}" _arch)
    set(_win_arch "win-${_arch}")
endif()

set(CPACK_PACKAGE_NAME soulfu)
set(CPACK_PACKAGE_VENDOR "SoulFu: Back From The Dead Project")
set(CPACK_PACKAGE_VERSION "${SOULFU_VERSION_EFFECTIVE}")
set(CPACK_PACKAGE_DESCRIPTION_SUMMARY "${PROJECT_DESCRIPTION}")
set(CPACK_PACKAGE_HOMEPAGE_URL "${PROJECT_HOMEPAGE_URL}")
set(CPACK_PACKAGE_CONTACT "xmeadow <eke@rosauntier.com>")
set(CPACK_RESOURCE_FILE_LICENSE "${_root}/packaging/license.txt")
set(CPACK_PACKAGE_INSTALL_DIRECTORY "SoulFu")
set(CPACK_PACKAGE_EXECUTABLES soulfu SoulFu)
set(CPACK_PACKAGE_DIRECTORY "${CMAKE_BINARY_DIR}/packages")
set(CPACK_STRIP_FILES ON)
set(CPACK_PROJECT_CONFIG_FILE "${_root}/cmake/CPackOptions.cmake")

if(WIN32)
    set(CPACK_GENERATOR NSIS ZIP)
    set(CPACK_PACKAGE_FILE_NAME "soulfu-${CPACK_PACKAGE_VERSION}-${_win_arch}")

    set(CPACK_NSIS_PACKAGE_NAME "SoulFu")
    set(CPACK_NSIS_DISPLAY_NAME "SoulFu")
    set(CPACK_NSIS_MUI_ICON "${_root}/Chest.ico")
    set(CPACK_NSIS_MUI_UNIICON "${_root}/Chest.ico")
    set(CPACK_NSIS_INSTALLED_ICON_NAME "soulfu.exe")
    set(CPACK_NSIS_URL_INFO_ABOUT "${PROJECT_HOMEPAGE_URL}")
    set(CPACK_NSIS_HELP_LINK "${PROJECT_HOMEPAGE_URL}")
    set(CPACK_NSIS_MENU_LINKS "Manual.htm" "Manual")
    set(CPACK_CREATE_DESKTOP_LINKS soulfu)
    set(CPACK_NSIS_ENABLE_UNINSTALL_BEFORE_INSTALL ON)
    if(CMAKE_SIZEOF_VOID_P EQUAL 8)
        set(CPACK_NSIS_INSTALL_ROOT "$PROGRAMFILES64")
    endif()
else()
    set(CPACK_GENERATOR TGZ DEB)
    set(CPACK_PACKAGE_FILE_NAME "soulfu-${CPACK_PACKAGE_VERSION}-linux-${_arch}")

    set(CPACK_DEBIAN_FILE_NAME DEB-DEFAULT)
    set(CPACK_DEBIAN_PACKAGE_ARCHITECTURE "${_arch}")
    set(CPACK_DEBIAN_PACKAGE_SECTION games)
    set(CPACK_DEBIAN_PACKAGE_PRIORITY optional)
    find_program(DPKG_SHLIBDEPS dpkg-shlibdeps)
    if(DPKG_SHLIBDEPS)
        # Work out the library packages from what the binary links against.
        set(CPACK_DEBIAN_PACKAGE_SHLIBDEPS ON)
    else()
        set(CPACK_DEBIAN_PACKAGE_DEPENDS
            "libsdl2-2.0-0, libvorbis0a, libogg0, libgl1, libjpeg62-turbo | libjpeg62 | libjpeg8")
    endif()
endif()

include(CPack)
