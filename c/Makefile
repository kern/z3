TARGET_EXEC:=zelda3
SRCS:=$(wildcard src/*.c snes/*.c) third_party/gl_core/gl_core_3_1.c third_party/opus-1.3.1-stripped/opus_decoder_amalgam.c
OBJS:=$(SRCS:%.c=%.o)
CFLAGS:=$(if $(CFLAGS),$(CFLAGS),-O2 -Werror) -I .
CFLAGS:=${CFLAGS} $(shell sdl2-config --cflags)

SDLFLAGS:=$(shell sdl2-config --libs) -lm

.PHONY: all clean clean_obj clean_gen

all: $(TARGET_EXEC) ../zelda3_assets.dat
$(TARGET_EXEC): $(OBJS)
	$(CC) $^ -o $@ $(LDFLAGS) $(SDLFLAGS)
%.o : %.c
	$(CC) -c $(CFLAGS) $< -o $@

# The ROM and the pictures taken from it are one folder up. The Rust game uses
# them too.
../zelda3_assets.dat:
	@echo "Extracting game resources"
	cargo run --release --manifest-path ../Cargo.toml -p z3-extract -- --folder ../extract --extract-from-rom

clean: clean_obj clean_gen
clean_obj:
	@$(RM) $(OBJS) $(TARGET_EXEC)
clean_gen:
	@$(RM) ../zelda3_assets.dat
