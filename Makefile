# ps3-rust Makefile

PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
TARGET = target/release/ps3

.PHONY: all build install uninstall test clean fmt check

all: build

build:
	cargo build --release

install: build
	install -d $(DESTDIR)$(BINDIR)
	install -m 755 $(TARGET) $(DESTDIR)$(BINDIR)/ps3
	@echo "Successfully installed ps3 to $(DESTDIR)$(BINDIR)/ps3"

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/ps3
	@echo "Removed $(DESTDIR)$(BINDIR)/ps3"

test:
	cargo test

check:
	cargo check

clean:
	cargo clean

fmt:
	cargo fmt
