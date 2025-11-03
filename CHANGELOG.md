# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.0.0] - 2025-11-03

### 🎉 Major Release - Production Ready

**Repository Migration**: Moved from GitLab to GitHub (https://github.com/TIVerse/dep-insight)

### Fixed

- **Critical**: `--config` flag now actually works across all commands
  - Added `analyze_project_with_config()` function that accepts custom config paths
  - All commands (analyze, duplicates, visualize, audit) now respect the `--config` flag
  - Config path is properly threaded through command handlers
- **Major**: Bundled D3.js locally for offline visualization
  - D3.js v7 now embedded in binary via `rust-embed` instead of CDN
  - Visualization works completely offline with no external dependencies
  - Eliminated supply-chain risk from external CDN
  - Tightened CSP to `script-src 'self'` only (removed CDN whitelist)
- **Major**: Improved SPDX license expression evaluation
  - Now uses proper `spdx` crate parser for correct precedence handling
  - Handles complex expressions with parentheses, AND, OR, and WITH operators
  - Recursive evaluation respects license policy correctly
  - No longer misclassifies valid dual-licensed combinations
  - **Note**: SPDX parser normalizes identifiers (e.g., "GPL-3.0-only" → "GPL-3.0"); update your config accordingly
- **Major**: Fixed dependency edge kind accuracy
  - Edge kinds now properly aggregate all `dep_kinds` (Development > Build > Normal)
  - No longer uses only first kind, preventing incorrect graph coloring
  - Dev/build dependencies now correctly marked in visualization
- **Security**: Enhanced HTML escaping
  - Now also escapes `</style` in addition to `</script` and `<!--`
  - Added guard in `app.js` to handle missing report data gracefully
  - Prevents runtime errors if HTML template is malformed

### Added

- **TTY-aware color detection**: Colors automatically disabled when output is piped
  - Uses `is-terminal` crate to detect TTY
  - Respects `NO_COLOR` environment variable
  - Manual override with `--no-color` still works
- **Meaningful config validation**: `config validate` now actually checks for issues
  - Detects unknown sections and keys in TOML
  - Validates value ranges (e.g., `max_heavy > 0`, `rate_limit_per_min > 0`)
  - Reports all warnings to help users fix configuration problems
- New dependency: `is-terminal` for TTY detection
- New dependency: `spdx` for proper license expression parsing

### Changed

- **Breaking**: Updated `GraphNode.kind` documentation to match implementation
  - Now documents `"root"` for workspace members and `"normal"` for dependencies
  - `GraphEdge.kind` no longer claims to support `"optional"`
- Removed unused dependencies: `tabled`
- Cleaned up unused utility functions in `utils.rs`
- Improved edge kind logic in `analyzer.rs` for better accuracy

### CI/CD

- Added `test-no-default` job to verify builds without default features
- Both GitHub Actions and GitLab CI now test feature matrix more thoroughly
- Ensures `--no-default-features` builds work correctly

## [0.3.0] - 2025-10-15

### Security

- Harden HTML visualization injection
  - Escape `</script` and `<!--` in embedded JSON to prevent script/context breakouts
  - Removed inline JS/CSS from `assets/web/index.html`; moved to `assets/web/app.js` and `assets/web/style.css`
  - Tightened CSP to remove `'unsafe-inline'`; kept D3 from CDN for now

### Changed

- Use precise dependency kinds from `resolve.nodes[].deps[].dep_kinds`
- Discover config from `workspace_root` rather than input dir
- Honor `audit.fetch` for offline auditing; no unconditional network fetch
- Global `--no-color` flag; consistent color behavior across commands and respect `NO_COLOR`
- Ensure parent directories are created before writing JSON/HTML outputs
- Improved visualization UX: window resize handling

### Added

- Minimal SPDX expression evaluation for license policies (`deny`/`warn`)
- New helper wrappers to provide colorless output for all commands

### CI/CD

- Pin GitLab CI Rust images to `rust:1.82` (keep MSRV job at `1.70`)

## [0.2.0] - 2025-01-14

### Fixed

- **Critical**: Fixed HTML visualization JSON injection bug that prevented graph rendering
  - Removed HTML escaping of JSON data in script tags (type="application/json" is safe for raw JSON)
  - Visualization now correctly loads and displays dependency graphs
- **Critical**: Fixed dependency graph edge construction to use resolved dependencies
  - Now uses `cargo_metadata::Resolve` instead of name-based matching
  - Correctly handles multiple versions of the same crate
  - Edges now connect to the actually resolved package versions
- **Major**: Fixed tree command to show proper recursive dependency tree
  - Implemented recursive traversal using resolved dependencies
  - Added cycle detection to prevent infinite loops
  - ASCII mode now uses proper ASCII characters (`|--`, `` `-- ``)
  - Added `--package` filter support
- **Major**: Fixed RustSec API type mismatch in vulnerability checking
  - Correctly converts `Option<Url>` to `Option<String>` for report serialization

### Changed

- **Breaking**: `analyze_project()` now requires `run_audit: bool` parameter
  - Prevents unwanted network calls during routine analysis
  - Security audits now opt-in via `--audit` flag or dedicated `audit` command
- Updated to MIT-only license (was dual MIT/Apache-2.0)
- Audit feature now properly gated behind CLI flags to avoid network calls in default analysis

### Added

- New `--audit` flag for `analyze` command to run security vulnerability checks
- Better error messages for missing resolve graph
- Improved dependency edge accuracy using cargo's resolution graph

## [0.1.0] - 2025-01-14

### Added

- Initial release of dep-insight
- `analyze` command for comprehensive dependency analysis
- `duplicates` command to find duplicate crate versions
- `tree` command to display dependency trees
- `visualize` command to generate interactive HTML graphs
- `audit` command for security and license auditing (with `audit` feature)
- `config validate` command to validate configuration files
- JSON and HTML output formats
- Support for cargo workspaces
- Configurable license policy enforcement via `.depinsight.toml`
- Heavy crate detection based on graph metrics
- Interactive D3.js visualization with dark/light mode
- Cross-platform support (Linux, macOS, Windows)
- Library API for programmatic use
- Comprehensive documentation and examples

### Features

- `web` (default): HTML visualization support
- `audit`: RustSec vulnerability scanning
- `online`: crates.io API integration

[Unreleased]: https://github.com/TIVerse/dep-insight/compare/v1.0.0...HEAD
[1.0.0]: https://github.com/TIVerse/dep-insight/compare/v0.3.0...v1.0.0
[0.3.0]: https://github.com/TIVerse/dep-insight/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/TIVerse/dep-insight/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/TIVerse/dep-insight/releases/tag/v0.1.0
