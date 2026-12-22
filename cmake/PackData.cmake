# Builds datafile.sdf. Run in script mode:
#
#   cmake -DSSC=... -DSDP=... -DSLC=... -DDATADIR=... -DLANGDIR=...
#         -DSTAGE=... -DOUTPUT=... -P PackData.cmake
#
# Steps: copy datadir into a fresh staging directory (leaving out any .RUN and
# .LAN files an old in-tree build left behind), compile the scripts there,
# convert the language files to .LAN, and pack the directory into OUTPUT.

foreach(var SSC SDP SLC DATADIR LANGDIR STAGE OUTPUT)
    if(NOT DEFINED ${var})
        message(FATAL_ERROR "PackData.cmake needs -D${var}=...")
    endif()
endforeach()

function(run_tool what)
    execute_process(COMMAND ${ARGN}
        RESULT_VARIABLE result
        OUTPUT_VARIABLE output
        ERROR_VARIABLE output)
    # ssc reports compile errors on stdout but may still exit with 0.
    if(NOT result EQUAL 0 OR output MATCHES "(^|\n)[ \t]*(ERROR|Error)[: ]")
        message(FATAL_ERROR "${what} failed (exit code ${result}):\n${output}")
    endif()
endfunction()

file(REMOVE_RECURSE "${STAGE}")
file(MAKE_DIRECTORY "${STAGE}")
file(COPY "${DATADIR}/" DESTINATION "${STAGE}"
    PATTERN "*.RUN" EXCLUDE
    PATTERN "*.LAN" EXCLUDE)


# Languages (see language/README.md): ENGLISH.txt is the master list of keys, the
# others are translations of it.  The keys become LANG_<KEY> defines in DEFINE.TXT.
file(GLOB languages "${LANGDIR}/*.txt")
foreach(txt IN LISTS languages)
    get_filename_component(name "${txt}" NAME_WE)
    if(name STREQUAL "ENGLISH")
        run_tool("Converting ${name}.txt" "${SLC}" --to-lan "${txt}" -o "${STAGE}/${name}.LAN")
    else()
        run_tool("Converting ${name}.txt" "${SLC}" --to-lan "${txt}" --base "${LANGDIR}/ENGLISH.txt" -o "${STAGE}/${name}.LAN")
    endif()
endforeach()
run_tool("Writing phrase numbers" "${SLC}" --defines "${LANGDIR}/ENGLISH.txt" -o "${STAGE}/LANGDEFS.tmp")
file(READ "${STAGE}/LANGDEFS.tmp" langdefs)
file(APPEND "${STAGE}/DEFINE.TXT" "${langdefs}")
file(REMOVE "${STAGE}/LANGDEFS.tmp")

# After the languages: ssc's link check looks for the files the scripts name, such as
# ENGLISH.LAN.
message(STATUS "Compiling scripts")
run_tool("Compiling scripts" "${SSC}" -c -i "${STAGE}")

message(STATUS "Packing ${OUTPUT}")
file(REMOVE "${OUTPUT}")
run_tool("Packing data" "${SDP}" -p -n -i "${STAGE}" -o "${OUTPUT}")
