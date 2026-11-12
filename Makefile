APP_ID := org.codeberg.edryal.spoverlay
PREFIX ?= $(HOME)/.local
BINDIR := $(PREFIX)/bin
DATADIR := $(PREFIX)/share
BIN := target/release/spoverlay

.PHONY: build install uninstall

build:
	cargo build --release --locked

$(BIN): $(wildcard src/*) $(wildcard assets/*) Cargo.toml Cargo.lock
	cargo build --release --locked

install: $(BIN)
	install -Dm755 "$(BIN)" "$(DESTDIR)$(BINDIR)/spoverlay"
	install -Dm644 assets/tray-icon.png "$(DESTDIR)$(DATADIR)/icons/hicolor/256x256/apps/$(APP_ID).png"
	install -d "$(DESTDIR)$(DATADIR)/applications"
	sed "s|@BINDIR@|$(BINDIR)|" "assets/$(APP_ID).desktop" > "$(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop"

uninstall:
	rm -f "$(DESTDIR)$(BINDIR)/spoverlay"
	rm -f "$(DESTDIR)$(DATADIR)/icons/hicolor/256x256/apps/$(APP_ID).png"
	rm -f "$(DESTDIR)$(DATADIR)/applications/$(APP_ID).desktop"
