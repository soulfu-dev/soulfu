.PHONY: all clean

# Standalone build; the game's CMake build (tools/CMakeLists.txt) builds ssc too.
PROJECT=ssc
SRC=main.c ../script/src_compiler.c
INC=../script/src_compiler.h ../script/src_format.h

all: $(PROJECT)

$(PROJECT): $(SRC) $(INC)
	gcc -I../script -fno-strict-aliasing -fwrapv -o $(PROJECT) $(SRC)

clean:
	-rm -f $(PROJECT)
