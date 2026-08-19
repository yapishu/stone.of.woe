SHELL := /bin/zsh
.SHELLFLAGS := -c
#
TARGET := xtensa-esp32s3-none-elf
APP := stone-of-woe
BIN := target/$(TARGET)/release/$(APP)
PORT ?= /dev/ttyACM0

.PHONY: build flash monitor fmt clean help

build:
	@. $(HOME)/export-esp.sh && \
	cargo +esp -Zbuild-std=core,alloc build --release --target $(TARGET)

flash: build
	@espflash flash --port $(PORT) $(BIN)

monitor:
	@espflash monitor --port $(PORT)

fmt:
	@cargo fmt --all

clean:
	@cargo clean

help:
	@echo "Targets:"
	@echo "  make build                Build release firmware"
	@echo "  make flash PORT=/dev/ttyACM0  Build and flash over USB"
	@echo "  make monitor PORT=/dev/ttyACM0  Open serial monitor"
	@echo "  make fmt                  Format Rust sources"
	@echo "  make clean                Remove build artifacts"
