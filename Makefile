ROM = ../rust-m100-core/roms/dvi/m17.rom
.PHONY: all probe graphics test
all: test
probe:
	python3 tools/build.py
graphics:
	python3 tools/crt.py "$(ROM)"
	python3 tools/layout.py "$(ROM)"
test: probe graphics check-game
	cargo run --release --locked -- 100
	python3 tools/verify.py 100
	cargo run --release --locked -- 102
	python3 tools/verify.py 102
	python3 tools/stress.py
	python3 tools/verify.py stress

.PHONY: game play check-game disk
game:
	python3 tools/game.py
	cargo build --locked --release --bin drop

disk: game
	target/release/drop disk

check-game: disk
	target/release/drop test 100
	target/release/drop test 102
	python3 tools/tiles.py
	PYTHONPATH=tools python3 -c "import crt; crt.png('docs/game.png',open('build/game.raw','rb').read(),640,1280,960)"

build/Play: tools/Play.swift
	mkdir -p build
	swiftc -O -module-cache-path build/swift-cache $< -o $@

play: game build/Play
	./build/Play

.PHONY: relocate
relocate: game
	python3 tools/relocate.py
	target/release/drop relocate
	python3 music/demo.py

.PHONY: music
music:
	python3 music/build.py
	cargo run --locked --release --bin drop -- music
	python3 music/build.py wav

.PHONY: gotek
gotek: relocate
	python3 tools/gotek.py
	target/release/drop relocate gotek
	PYTHONPATH=tools python3 music/menu.py

.PHONY: release
release: gotek
	python3 tools/release.py
