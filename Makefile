ROM = ../rust-m100-core/roms/dvi/m17.rom
.PHONY: all probe graphics test
all: test
probe:
	python3 tools/build.py
graphics:
	python3 tools/crt.py "$(ROM)"
	python3 tools/layout.py "$(ROM)"
test: probe graphics
	cargo run --release --locked -- 100
	python3 tools/verify.py 100
	cargo run --release --locked -- 102
	python3 tools/verify.py 102
	python3 tools/stress.py
	python3 tools/verify.py stress
