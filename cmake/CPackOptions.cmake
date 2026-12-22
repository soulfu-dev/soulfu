# Per-generator CPack settings (CPACK_PROJECT_CONFIG_FILE), read when cpack runs.

if(CPACK_GENERATOR STREQUAL "DEB")
    # Debian packages always install under /usr. The game finds the data
    # relative to itself, so this needn't match CMAKE_INSTALL_PREFIX.
    set(CPACK_PACKAGING_INSTALL_PREFIX "/usr")
elseif(CPACK_GENERATOR MATCHES "^(TGZ|TXZ|ZIP)$")
    # Archives are relocatable: no prefix inside the top-level directory.
    set(CPACK_PACKAGING_INSTALL_PREFIX "")
endif()
