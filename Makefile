PKG ?= pkg-config

TARGET = soulfu
SRC = source/soulfu.c
DEP = $(wildcard source/*.c source/*.h)
LDLIBS = -lm $(shell $(PKG) --libs sdl2 ogg libjpeg vorbis gl)
FLAGS =

debug: all
debug: FLAGS += -g -DDEVTOOL -rdynamic
.PHONY: debug

release: all
release: FLAGS += -DSDF_PATH="\"/usr/share/soulfu/datafile.sdf\""
.PHONY: release

all: $(TARGET) data
.PHONY: all

# Game built with AddressSanitizer and UndefinedBehaviorSanitizer, for testing:
#     make asan && SOULFU_BINARY=./soulfu-asan make test-smoke
# Misaligned access and shifts of negative numbers are everywhere in the old
# code and harmless with GCC, so those two checks are off for now.
SANITIZE = -fsanitize=address,undefined -fno-sanitize=alignment,shift-base
asan: $(TARGET)-asan data
.PHONY: asan

$(TARGET)-asan: $(DEP)
	$(CC) -g -O1 -fno-omit-frame-pointer $(SANITIZE) -DDEVTOOL -o $@ -Isource $(SRC) $(LDLIBS)

$(TARGET): $(DEP)
	$(CC) $(FLAGS) -o $@ -Isource $(SRC) $(LDLIBS)

include common.mk
