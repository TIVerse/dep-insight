# Contributing to dep-insight

Thank you for your interest in contributing to dep-insight! This document provides guidelines and instructions for contributing.

## Code of Conduct

This project adheres to the Contributor Covenant Code of Conduct. By participating, you are expected to uphold this code. Please report unacceptable behavior to the project maintainers.

## How to Contribute

### Reporting Bugs

Before creating bug reports, please check existing issues to avoid duplicates. When creating a bug report, include:

- A clear, descriptive title
- Steps to reproduce the issue
- Expected vs actual behavior
- Your environment (OS, Rust version, dep-insight version)
- Any relevant logs or error messages

### Suggesting Enhancements

Enhancement suggestions are welcome! Please provide:

- A clear description of the enhancement
- Use cases and examples
- Why this would be useful to other users
- Any implementation ideas (optional)

### Pull Requests

1. **Fork the repository** and create your branch from `main`
2. **Make your changes**:
   - Follow the existing code style (use `cargo fmt`)
   - Add tests for new functionality
   - Update documentation as needed
   - Ensure all tests pass (`cargo test --all`)
3. **Commit your changes** using [Conventional Commits](https://www.conventionalcommits.org/):
   - `feat:` for new features
   - `fix:` for bug fixes
   - `docs:` for documentation changes
   - `test:` for test changes
   - `refactor:` for refactoring
   - `chore:` for maintenance tasks
4. **Push to your fork** and submit a pull request to `main`
5. **Wait for review** and address any feedback

## Development Setup

### Prerequisites

- Rust 1.70 or later
- Git
- A code editor (VS Code with rust-analyzer recommended)

### Building

```bash
# Clone your fork
git clone https://gitlab.com/YOUR_USERNAME/dep-insight.git
cd dep-insight

# Build the project
cargo build

# Run tests
cargo test --all

# Run with your changes
cargo run -- analyze .
```

### Testing

```bash
# Run all tests
cargo test --all

# Run specific test
cargo test test_name

# Run with all features
cargo test --all-features

# Run integration tests
cargo test --test integration
```

### Code Style

We use standard Rust formatting and linting:

```bash
# Format code
cargo fmt --all

# Run clippy
cargo clippy --all-targets -- -D warnings
```

### Documentation

- All public APIs must have doc comments
- Use the project's comment style (friendly, lowercase, 12-year-old voice)
- Include examples in doc comments where appropriate
- Update README.md for user-facing changes

### Comment Style

Every function should have comments following this format:

```rust
/// purpose: what this function does in simple words
/// params: param_name -> what it's for
/// args: any config or flags it uses
/// raise: what errors can happen
/// returns: what comes back
pub fn my_function(param: Type) -> Result<Output> {
    // ...
}
```

## Project Structure

```
dep-insight/
├── src/
│   ├── main.rs          # CLI entry point
│   ├── lib.rs           # Library API
│   ├── analyzer.rs      # Graph analysis
│   ├── parser.rs        # Cargo metadata parsing
│   ├── report.rs        # Report data structures
│   ├── risk.rs          # Security/license checks
│   ├── visualize.rs     # HTML generation
│   ├── config.rs        # Configuration handling
│   └── utils.rs         # Utilities
├── assets/web/          # HTML/JS assets
├── tests/               # Integration tests
│   ├── integration.rs
│   └── samples/         # Test fixtures
└── ...
```

## Release Process

(For maintainers)

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Commit: `chore: release v0.x.0`
4. Tag: `git tag v0.x.0`
5. Push: `git push origin main --tags`
6. Publish: `cargo publish`

## Questions?

Feel free to open an issue for questions or discussion!

## License

By contributing, you agree that your contributions will be dual-licensed under MIT and Apache-2.0, matching the project's license.
