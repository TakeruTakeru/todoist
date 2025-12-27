.PHONY: build release clean install cross-all skill-zips

# Default target
build:
	cargo build --release

# Build for current platform
release:
	cargo build --release
	@echo "Binary: target/release/td"

# Install locally
install:
	cargo install --path .

# Clean build artifacts
clean:
	cargo clean
	rm -rf dist

# Build for all supported targets (requires cross or cargo-zigbuild)
# Install: cargo install cross
cross-all: cross-linux-x64 cross-linux-arm64 cross-macos-x64 cross-macos-arm64 cross-windows-x64 cross-windows-arm64

cross-linux-x64:
	cross build --release --target x86_64-unknown-linux-gnu
	@mkdir -p dist
	cp target/x86_64-unknown-linux-gnu/release/td dist/td-linux-x64

cross-linux-arm64:
	cross build --release --target aarch64-unknown-linux-gnu
	@mkdir -p dist
	cp target/aarch64-unknown-linux-gnu/release/td dist/td-linux-arm64

cross-macos-x64:
	cargo build --release --target x86_64-apple-darwin
	@mkdir -p dist
	cp target/x86_64-apple-darwin/release/td dist/td-macos-x64

cross-macos-arm64:
	cargo build --release --target aarch64-apple-darwin
	@mkdir -p dist
	cp target/aarch64-apple-darwin/release/td dist/td-macos-arm64

cross-windows-x64:
	cross build --release --target x86_64-pc-windows-gnu
	@mkdir -p dist
	cp target/x86_64-pc-windows-gnu/release/td.exe dist/td-windows-x64.exe

cross-windows-arm64:
	cross build --release --target aarch64-pc-windows-gnullvm
	@mkdir -p dist
	cp target/aarch64-pc-windows-gnullvm/release/td.exe dist/td-windows-arm64.exe

# Package skill zips for each platform (from existing binaries in dist/)
skill-zips: skill-linux-x64 skill-linux-arm64 skill-macos-x64 skill-macos-arm64 skill-windows-x64 skill-windows-arm64
	@echo "Created skill packages:"
	@ls -la dist/todo-manager-*.zip

skill-linux-x64:
	@mkdir -p dist/tmp-linux-x64/bin
	@cp dist/td-linux-x64 dist/tmp-linux-x64/bin/td
	@cp .claude/skills/todo-manager/SKILL.md dist/tmp-linux-x64/
	@cd dist/tmp-linux-x64 && zip -r ../todo-manager-linux-x64.zip .
	@rm -rf dist/tmp-linux-x64

skill-linux-arm64:
	@mkdir -p dist/tmp-linux-arm64/bin
	@cp dist/td-linux-arm64 dist/tmp-linux-arm64/bin/td
	@cp .claude/skills/todo-manager/SKILL.md dist/tmp-linux-arm64/
	@cd dist/tmp-linux-arm64 && zip -r ../todo-manager-linux-arm64.zip .
	@rm -rf dist/tmp-linux-arm64

skill-macos-x64:
	@mkdir -p dist/tmp-macos-x64/bin
	@cp dist/td-macos-x64 dist/tmp-macos-x64/bin/td
	@cp .claude/skills/todo-manager/SKILL.md dist/tmp-macos-x64/
	@cd dist/tmp-macos-x64 && zip -r ../todo-manager-macos-x64.zip .
	@rm -rf dist/tmp-macos-x64

skill-macos-arm64:
	@mkdir -p dist/tmp-macos-arm64/bin
	@cp dist/td-macos-arm64 dist/tmp-macos-arm64/bin/td
	@cp .claude/skills/todo-manager/SKILL.md dist/tmp-macos-arm64/
	@cd dist/tmp-macos-arm64 && zip -r ../todo-manager-macos-arm64.zip .
	@rm -rf dist/tmp-macos-arm64

skill-windows-x64:
	@mkdir -p dist/tmp-windows-x64/bin
	@cp dist/td-windows-x64.exe dist/tmp-windows-x64/bin/td.exe
	@cp .claude/skills/todo-manager/SKILL.md dist/tmp-windows-x64/
	@cd dist/tmp-windows-x64 && zip -r ../todo-manager-windows-x64.zip .
	@rm -rf dist/tmp-windows-x64

skill-windows-arm64:
	@mkdir -p dist/tmp-windows-arm64/bin
	@cp dist/td-windows-arm64.exe dist/tmp-windows-arm64/bin/td.exe
	@cp .claude/skills/todo-manager/SKILL.md dist/tmp-windows-arm64/
	@cd dist/tmp-windows-arm64 && zip -r ../todo-manager-windows-arm64.zip .
	@rm -rf dist/tmp-windows-arm64
