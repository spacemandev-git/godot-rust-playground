# Command Reference

Quick command reference for playground project development.

## Project Paths

```bash
# Project root
cd /Users/spacemandev/Projects/omakase-gaming/godot/playground

# Rust crate
cd /Users/spacemandev/Projects/omakase-gaming/godot/playground/playground-crate
```

## Rust / Cargo Commands

### Building

```bash
# Debug build (fast compile, slow runtime, better errors)
cargo build

# Release build (slow compile, fast runtime, optimized)
cargo build --release

# Check compilation without building
cargo check

# Build and watch for changes (requires cargo-watch)
cargo watch -x build
```

### Testing

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture
```

### Code Quality

```bash
# Format code
cargo fmt

# Check formatting without modifying
cargo fmt -- --check

# Run linter
cargo clippy

# Run linter with all warnings
cargo clippy -- -W clippy::all

# Fix auto-fixable lints
cargo clippy --fix
```

### Maintenance

```bash
# Clean build artifacts
cargo clean

# Update dependencies
cargo update

# Check for outdated dependencies
cargo outdated  # Requires: cargo install cargo-outdated

# Show dependency tree
cargo tree

# Show size of dependencies
cargo bloat  # Requires: cargo install cargo-bloat
```

### Documentation

```bash
# Generate and open documentation
cargo doc --open

# Generate docs for dependencies too
cargo doc --open --document-private-items
```

## Godot Commands

### From Terminal

```bash
# Open project in Godot editor
godot --editor --path /Users/spacemandev/Projects/omakase-gaming/godot/playground

# Run project headless (no editor)
godot --path /Users/spacemandev/Projects/omakase-gaming/godot/playground

# Export project (after export presets configured)
godot --export-release "macOS" output.zip
```

### Project Management

```bash
# List scenes in project
find . -name "*.tscn"

# List scripts
find . -name "*.gd"

# List resources
find . -name "*.tres"
```

## File Operations

### Creating Modules

```bash
# Create new Rust module directory
mkdir -p playground-crate/src/nodes
touch playground-crate/src/nodes/mod.rs

# Create new node file
touch playground-crate/src/nodes/player.rs
```

### Finding Files

```bash
# Find Rust files
find playground-crate/src -name "*.rs"

# Find Godot scenes
find . -name "*.tscn" -not -path "./.godot/*"

# Find documentation
find . -name "*.md" -maxdepth 1
```

## Git Commands

### Basic Operations

```bash
# Check status
git status

# Stage all changes
git add .

# Commit with message
git commit -m "feat: add player controller"

# Push to remote
git push origin main
```

### Branch Management

```bash
# Create new branch
git checkout -b feature/new-feature

# Switch branches
git checkout main

# List branches
git branch -a

# Delete branch
git branch -d feature/old-feature
```

### Viewing History

```bash
# Show commit log
git log --oneline

# Show changes
git diff

# Show changes for specific file
git diff playground-crate/src/lib.rs
```

## Development Workflow Commands

### Complete Build Cycle

```bash
# 1. Navigate to Rust crate
cd playground-crate

# 2. Check code compiles
cargo check

# 3. Format code
cargo fmt

# 4. Run linter
cargo clippy

# 5. Build library
cargo build

# 6. Verify library exists
ls -lh target/debug/libplayground_crate.dylib

# 7. Return to project root
cd ..

# 8. Open in Godot (or restart if already open)
# Godot will reload the extension
```

### Quick Rebuild

```bash
cd playground-crate && cargo build && cd ..
```

### Clean Rebuild

```bash
cd playground-crate && cargo clean && cargo build && cd ..
```

## Verification Commands

### Check Setup

```bash
# Verify Rust installation
rustc --version

# Verify Cargo
cargo --version

# Verify gdext dependency
cd playground-crate && cargo tree | grep godot

# Check compilation
cargo check

# Build library
cargo build

# Verify library file (macOS)
ls target/debug/libplayground_crate.dylib
```

### Check Project Files

```bash
# Verify project structure
ls -la

# Check GDExtension config
cat playground.gdextension

# Check Godot project config
cat project.godot

# Check Cargo manifest
cat playground-crate/Cargo.toml
```

## Debugging Commands

### Rust Debugging

```bash
# Build with debug symbols
cargo build

# Run with backtrace
RUST_BACKTRACE=1 godot --path .

# Run with full backtrace
RUST_BACKTRACE=full godot --path .

# Check for memory leaks (macOS)
leaks --atExit -- godot --path .
```

### Godot Debugging

```bash
# Run with verbose output
godot --path . --verbose

# Run with specific log level
godot --path . --log-level 3

# Run in debug mode
godot --path . --debug
```

## Performance Commands

### Profiling

```bash
# Build release version
cargo build --release

# Profile with Instruments (macOS)
instruments -t "Time Profiler" godot -- --path .

# Check binary size
ls -lh playground-crate/target/release/libplayground_crate.dylib

# Analyze binary bloat
cd playground-crate && cargo bloat --release
```

### Benchmarking

```bash
# Run benchmarks (if configured)
cargo bench

# Profile with flamegraph
cargo flamegraph  # Requires: cargo install flamegraph
```

## Code Generation

### Create New Node Template

```bash
# Create file
cat > playground-crate/src/nodes/new_node.rs << 'EOF'
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct NewNode {
    base: Base<Node>,
}

#[godot_api]
impl INode for NewNode {
    fn init(base: Base<Node>) -> Self {
        Self { base }
    }

    fn ready(&mut self) {
        godot_print!("NewNode ready!");
    }
}

#[godot_api]
impl NewNode {
    #[func]
    pub fn example_method(&self) {
        godot_print!("Method called!");
    }
}
EOF
```

## Environment Setup

### Install Tools

```bash
# Install rust-analyzer
rustup component add rust-analyzer

# Install cargo-watch for auto-rebuild
cargo install cargo-watch

# Install cargo-edit for managing dependencies
cargo install cargo-edit

# Install cargo-outdated
cargo install cargo-outdated

# Install cargo-bloat
cargo install cargo-bloat
```

### Configure IDE

```bash
# VS Code: Install rust-analyzer extension
code --install-extension rust-lang.rust-analyzer

# VS Code: Install Godot Tools
code --install-extension geequlim.godot-tools
```

## Quick Checks

### Is Everything Working?

```bash
# One-liner to check everything
cd /Users/spacemandev/Projects/omakase-gaming/godot/playground && \
cd playground-crate && \
cargo check && \
echo "✓ Rust compiles" && \
cargo build && \
echo "✓ Library built" && \
ls target/debug/libplayground_crate.dylib && \
echo "✓ Library exists" && \
cd .. && \
echo "✓ All checks passed!"
```

### Quick Status Check

```bash
# Show project status
echo "Rust version:" && rustc --version && \
echo "Cargo version:" && cargo --version && \
echo "Library status:" && \
ls -lh playground-crate/target/debug/libplayground_crate.dylib 2>/dev/null && \
echo "✓ Setup looks good!" || echo "⚠ Library not built yet"
```

## Aliases (Optional)

Add to your `~/.zshrc` or `~/.bashrc`:

```bash
# Project aliases
alias pgr='cd /Users/spacemandev/Projects/omakase-gaming/godot/playground'
alias pgbuild='cd playground-crate && cargo build && cd ..'
alias pgcheck='cd playground-crate && cargo check && cd ..'
alias pgclean='cd playground-crate && cargo clean && cd ..'
alias pgfmt='cd playground-crate && cargo fmt && cd ..'
alias pglint='cd playground-crate && cargo clippy && cd ..'
alias pgtest='cd playground-crate && cargo test && cd ..'

# Quick Godot launch
alias pggodot='godot --editor --path /Users/spacemandev/Projects/omakase-gaming/godot/playground'
```

Then reload shell:
```bash
source ~/.zshrc  # or ~/.bashrc
```

## Common Workflows

### Make Changes and Test

```bash
# 1. Edit Rust code
code playground-crate/src/lib.rs

# 2. Build
cd playground-crate && cargo build && cd ..

# 3. Test in Godot (restart editor if needed)
pggodot  # If you set up alias
# Or: godot --editor --path .
```

### Add New Dependency

```bash
cd playground-crate

# Add dependency
cargo add serde
cargo add serde_json

# Or edit Cargo.toml and run:
cargo update
```

### Update Dependencies

```bash
cd playground-crate

# Update all
cargo update

# Update specific
cargo update -p godot
```

### Full Reset

```bash
# Clean everything and rebuild
cd playground-crate
cargo clean
cargo build
cd ..

# Or restart Godot after cleaning
```

## Troubleshooting Commands

### Library Not Loading

```bash
# Check library exists
ls -l playground-crate/target/debug/libplayground_crate.dylib

# Check GDExtension config
cat playground.gdextension

# Rebuild library
cd playground-crate && cargo clean && cargo build && cd ..

# Check for errors in build
cd playground-crate && cargo build 2>&1 | grep -i error
```

### Compilation Errors

```bash
# Get detailed error info
cd playground-crate && cargo build --verbose

# Check specific dependency version
cargo tree | grep godot

# Update dependencies
cargo update
```

### Runtime Errors

```bash
# Run with backtrace
RUST_BACKTRACE=1 godot --path .

# Check Godot logs
tail -f ~/.local/share/godot/logs/*
```

## Reference

For more detailed information, see:
- `QUICK_REFERENCE.md` - Code snippets
- `GDEXT_PATTERNS.md` - Detailed patterns
- `PROJECT_CONVENTIONS.md` - Standards
- `../README.md` - Setup and troubleshooting
