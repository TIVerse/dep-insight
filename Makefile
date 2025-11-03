# Makefile for dep-insight
# Your Rust Project's Detective Friend!

.PHONY: help install uninstall build build-release test test-all test-unit test-integration \
        lint fmt clippy check clean run run-analyze run-duplicates run-tree run-visualize \
        doc doc-open publish publish-dry-run ci pre-commit update verify-msrv all

# Default target
.DEFAULT_GOAL := help

# Variables
CARGO := cargo
BINARY_NAME := cargo-dep-insight
INSTALL_PATH := $(shell $(CARGO) install --list | grep -q $(BINARY_NAME) && echo "installed" || echo "not installed")

## help: show this help message
help:
	@echo "dep-insight Makefile Commands"
	@echo "=============================="
	@echo ""
	@echo "Installation:"
	@echo "  make install          - install dep-insight locally"
	@echo "  make uninstall        - uninstall dep-insight"
	@echo "  make update           - update dependencies"
	@echo ""
	@echo "Building:"
	@echo "  make build            - build debug version"
	@echo "  make build-release    - build optimized release version"
	@echo "  make all              - build everything"
	@echo ""
	@echo "Testing:"
	@echo "  make test             - run all tests"
	@echo "  make test-unit        - run unit tests only"
	@echo "  make test-integration - run integration tests only"
	@echo "  make test-all         - run tests with all features"
	@echo ""
	@echo "Code Quality:"
	@echo "  make lint             - run all linters (fmt + clippy)"
	@echo "  make fmt              - format code"
	@echo "  make clippy           - run clippy linter"
	@echo "  make check            - quick compile check"
	@echo ""
	@echo "Running:"
	@echo "  make run              - run help command"
	@echo "  make run-analyze      - analyze current project"
	@echo "  make run-duplicates   - show duplicates in current project"
	@echo "  make run-tree         - show dependency tree"
	@echo "  make run-visualize    - generate HTML visualization"
	@echo ""
	@echo "Documentation:"
	@echo "  make doc              - generate documentation"
	@echo "  make doc-open         - generate and open documentation"
	@echo ""
	@echo "Publishing:"
	@echo "  make publish-dry-run  - test publish process"
	@echo "  make publish          - publish to crates.io"
	@echo ""
	@echo "CI/CD:"
	@echo "  make ci               - run all CI checks locally"
	@echo "  make pre-commit       - run checks before committing"
	@echo "  make verify-msrv      - verify MSRV compatibility"
	@echo ""
	@echo "Cleanup:"
	@echo "  make clean            - remove build artifacts"
	@echo ""

## install: install dep-insight to your system
install:
	@echo "📦 Installing dep-insight..."
	$(CARGO) install --path . --locked
	@echo "✅ Installation complete!"
	@echo "Run 'cargo dep-insight --help' to get started"

## uninstall: uninstall dep-insight from your system
uninstall:
	@echo "🗑️  Uninstalling dep-insight..."
	$(CARGO) uninstall $(BINARY_NAME) || echo "dep-insight is not installed"
	@echo "✅ Uninstall complete!"

## update: update all dependencies
update:
	@echo "🔄 Updating dependencies..."
	$(CARGO) update
	@echo "✅ Dependencies updated!"

## build: build debug version
build:
	@echo "🔨 Building debug version..."
	$(CARGO) build
	@echo "✅ Build complete: target/debug/$(BINARY_NAME)"

## build-release: build optimized release version
build-release:
	@echo "🚀 Building release version..."
	$(CARGO) build --release --locked
	@echo "✅ Release build complete: target/release/$(BINARY_NAME)"

## all: build everything
all: build build-release
	@echo "✅ All builds complete!"

## test: run all tests
test:
	@echo "🧪 Running all tests..."
	$(CARGO) test --all --locked
	@echo "✅ All tests passed!"

## test-unit: run unit tests only
test-unit:
	@echo "🧪 Running unit tests..."
	$(CARGO) test --lib
	@echo "✅ Unit tests passed!"

## test-integration: run integration tests only
test-integration:
	@echo "🧪 Running integration tests..."
	$(CARGO) test --test integration
	@echo "✅ Integration tests passed!"

## test-all: run tests with all features enabled
test-all:
	@echo "🧪 Running tests with all features..."
	$(CARGO) test --all-features --locked
	@echo "✅ All feature tests passed!"

## lint: run all linters (fmt + clippy)
lint: fmt clippy
	@echo "✅ All linting checks passed!"

## fmt: format code with rustfmt
fmt:
	@echo "✨ Formatting code..."
	$(CARGO) fmt --all -- --check
	@echo "✅ Code formatting is correct!"

## fmt-fix: auto-format code
fmt-fix:
	@echo "✨ Auto-formatting code..."
	$(CARGO) fmt --all
	@echo "✅ Code formatted!"

## clippy: run clippy linter
clippy:
	@echo "📎 Running clippy..."
	$(CARGO) clippy --all-targets --all-features -- -D warnings
	@echo "✅ Clippy checks passed!"

## check: quick compile check
check:
	@echo "🔍 Running quick compile check..."
	$(CARGO) check --all
	@echo "✅ Compile check passed!"

## clean: remove build artifacts
clean:
	@echo "🧹 Cleaning build artifacts..."
	$(CARGO) clean
	@echo "✅ Clean complete!"

## run: run the help command
run:
	@echo "🏃 Running dep-insight help..."
	$(CARGO) run -- dep-insight --help

## run-analyze: analyze current project
run-analyze:
	@echo "🔍 Analyzing current project..."
	$(CARGO) run -- dep-insight analyze . --no-color

## run-duplicates: show duplicates in current project
run-duplicates:
	@echo "🔍 Finding duplicates..."
	$(CARGO) run -- dep-insight duplicates .

## run-tree: show dependency tree
run-tree:
	@echo "🌳 Showing dependency tree..."
	$(CARGO) run -- dep-insight tree .

## run-visualize: generate HTML visualization
run-visualize:
	@echo "🎨 Generating visualization..."
	$(CARGO) run -- dep-insight visualize . --out deps.html --no-open
	@echo "✅ Visualization saved to deps.html"

## doc: generate documentation
doc:
	@echo "📚 Generating documentation..."
	$(CARGO) doc --no-deps
	@echo "✅ Documentation generated!"

## doc-open: generate and open documentation
doc-open:
	@echo "📚 Generating and opening documentation..."
	$(CARGO) doc --no-deps --open
	@echo "✅ Documentation opened in browser!"

## publish-dry-run: test the publish process
publish-dry-run:
	@echo "🔍 Running publish dry-run..."
	$(CARGO) publish --dry-run
	@echo "✅ Dry-run complete! Ready to publish."

## publish: publish to crates.io (use with caution!)
publish:
	@echo "🚀 Publishing to crates.io..."
	@echo "⚠️  This will publish version $(shell grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)"
	@read -p "Are you sure? [y/N] " -n 1 -r; \
	echo; \
	if [[ $$REPLY =~ ^[Yy]$$ ]]; then \
		$(CARGO) publish; \
		echo "✅ Published successfully!"; \
	else \
		echo "❌ Publish cancelled."; \
	fi

## ci: run all CI checks locally
ci: fmt clippy test build-release
	@echo ""
	@echo "✅ All CI checks passed!"
	@echo "Your code is ready for commit/push."

## pre-commit: run checks before committing
pre-commit: fmt-fix clippy test
	@echo ""
	@echo "✅ Pre-commit checks passed!"
	@echo "Ready to commit."

## verify-msrv: verify MSRV (1.70) compatibility
verify-msrv:
	@echo "🔍 Verifying MSRV compatibility (Rust 1.70)..."
	@echo "Note: This requires Rust 1.70 to be installed"
	@if command -v rustup >/dev/null 2>&1; then \
		rustup run 1.70 cargo test --all --locked || echo "⚠️  MSRV verification requires Rust 1.70"; \
	else \
		echo "⚠️  rustup not found, skipping MSRV check"; \
	fi

## bench: run benchmarks (if any)
bench:
	@echo "📊 Running benchmarks..."
	$(CARGO) bench
	@echo "✅ Benchmarks complete!"

## watch: watch for changes and rebuild
watch:
	@echo "👀 Watching for changes..."
	@if command -v cargo-watch >/dev/null 2>&1; then \
		cargo watch -x check -x test; \
	else \
		echo "❌ cargo-watch not installed. Install with: cargo install cargo-watch"; \
	fi

## coverage: generate test coverage report
coverage:
	@echo "📊 Generating coverage report..."
	@if command -v cargo-tarpaulin >/dev/null 2>&1; then \
		cargo tarpaulin --out Html --output-dir coverage; \
		echo "✅ Coverage report generated in coverage/"; \
	else \
		echo "❌ cargo-tarpaulin not installed. Install with: cargo install cargo-tarpaulin"; \
	fi

## audit: run security audit
audit:
	@echo "🔒 Running security audit..."
	@if command -v cargo-audit >/dev/null 2>&1; then \
		cargo audit; \
	else \
		echo "❌ cargo-audit not installed. Install with: cargo install cargo-audit"; \
		echo "Skipping audit..."; \
	fi

## outdated: check for outdated dependencies
outdated:
	@echo "📦 Checking for outdated dependencies..."
	@if command -v cargo-outdated >/dev/null 2>&1; then \
		cargo outdated; \
	else \
		echo "❌ cargo-outdated not installed. Install with: cargo install cargo-outdated"; \
	fi

## bloat: analyze binary size
bloat:
	@echo "📏 Analyzing binary size..."
	@if command -v cargo-bloat >/dev/null 2>&1; then \
		cargo bloat --release; \
	else \
		echo "❌ cargo-bloat not installed. Install with: cargo install cargo-bloat"; \
	fi

## tree-deps: show dependency tree (using cargo-tree)
tree-deps:
	@echo "🌳 Showing dependency tree..."
	$(CARGO) tree

## status: show project status
status:
	@echo "📊 dep-insight Project Status"
	@echo "=============================="
	@echo "Version:      $(shell grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)"
	@echo "Rust Version: $(shell rustc --version)"
	@echo "Cargo:        $(shell cargo --version)"
	@echo "Installed:    $(INSTALL_PATH)"
	@echo ""
	@echo "Build Artifacts:"
	@if [ -f "target/debug/$(BINARY_NAME)" ]; then \
		echo "  Debug:   ✅ ($(shell ls -lh target/debug/$(BINARY_NAME) 2>/dev/null | awk '{print $$5}'))"; \
	else \
		echo "  Debug:   ❌"; \
	fi
	@if [ -f "target/release/$(BINARY_NAME)" ]; then \
		echo "  Release: ✅ ($(shell ls -lh target/release/$(BINARY_NAME) 2>/dev/null | awk '{print $$5}'))"; \
	else \
		echo "  Release: ❌"; \
	fi
