# Playground - Godot 4.5 + Rust Project

A Godot 4.5 game project using Rust via gdext for high-performance game logic.

## Project Overview

- **Godot Version:** 4.5 (Forward Plus renderer)
- **Rust Edition:** 2024 (requires Rust 1.85+)
- **gdext:** master branch from https://github.com/godot-rust/gdext
- **Platform:** macOS (cross-platform ready)

## Project Structure

```
playground/
├── playground-crate/           # Rust crate (cdylib)
│   ├── src/
│   │   └── lib.rs             # Extension initialization
│   ├── Cargo.toml
│   └── target/                # Build artifacts
├── documentation/              # Reference documentation
│   ├── GDEXT_PATTERNS.md      # Rust/Godot patterns and examples
│   ├── GODOT_4_5_REFERENCE.md # Godot 4.5 API reference
│   ├── PROJECT_CONVENTIONS.md # Coding standards
│   ├── QUICK_REFERENCE.md     # Quick code snippets
│   └── COMMANDS.md            # Command reference
├── playground.gdextension      # GDExtension configuration
├── project.godot              # Godot project file
└── README.md                  # This file
```

## Quick Start

### Prerequisites

- Rust 1.85+ (for edition 2024 support)
- Godot 4.5
- Git

### 1. Build the Rust Extension

```bash
cd playground-crate
cargo build          # Debug build (faster compilation)
cargo build --release  # Release build (optimized)
```

### 2. Open in Godot

1. Launch Godot 4.5
2. Import project by selecting `project.godot`
3. Check the output console for: `playground-crate extension initialized (Scene level)`
4. Verify no errors appear in the console

### 3. Verify Setup

After opening in Godot:
- Check Output panel for extension initialization message
- Verify no errors in the console
- Rust classes will be available in the node creation menu (once you add them)

## Development Workflow

### Typical Development Cycle

1. Write Rust code in `playground-crate/src/`
2. Build: `cargo build` (debug) or `cargo build --release`
3. Godot auto-reloads extension (may require editor restart)
4. Test in Godot editor
5. Iterate

### Adding New Rust Classes

Example: Creating a Player node

**1. Create module structure:**

```bash
cd playground-crate/src
mkdir -p nodes
```

**2. Create `nodes/mod.rs`:**

```rust
pub mod player;
```

**3. Create `nodes/player.rs`:**

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=CharacterBody2D)]
pub struct Player {
    base: Base<CharacterBody2D>,

    #[export]
    pub speed: f32,
}

#[godot_api]
impl ICharacterBody2D for Player {
    fn init(base: Base<CharacterBody2D>) -> Self {
        Self {
            base,
            speed: 200.0,
        }
    }

    fn ready(&mut self) {
        godot_print!("Player ready!");
    }

    fn physics_process(&mut self, _delta: f64) {
        // Your game logic here
    }
}
```

**4. Update `lib.rs`:**

```rust
mod nodes;
pub use nodes::*;
```

**5. Build and test:**

```bash
cargo build
```

Then in Godot, create a new node and search for "Player".

## Common Commands

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Check without building
cargo check
```

### Code Quality

```bash
# Format code
cargo fmt

# Run linter
cargo clippy

# Run tests
cargo test
```

### Maintenance

```bash
# Clean build artifacts
cargo clean

# Update dependencies
cargo update
```

See `documentation/COMMANDS.md` for complete command reference.

## Troubleshooting

### Extension Not Loading

**Symptoms:**
- No initialization message in Godot console
- Rust classes not available in editor

**Solutions:**
- Verify `playground.gdextension` paths are correct
- Check that library file exists: `playground-crate/target/debug/libplayground_crate.dylib`
- Check Godot console for error messages
- Try editor restart

### Compilation Errors

**Rust version too old:**
```bash
# Check version
rustc --version  # Should be 1.85+

# Update Rust
rustup update
```

**Dependency issues:**
```bash
# Update dependencies
cargo update

# Clean build
cargo clean && cargo build
```

### Runtime Errors

**Enable better error messages:**
```bash
# Set backtrace environment variable
export RUST_BACKTRACE=1

# Use debug build for better errors
cargo build
```

**Check Godot console:**
- Look for Rust panic messages
- Check for GDExtension errors
- Use `godot_print!()` macro for logging

### Hot Reload Not Working

- Hot reload support is limited in gdext
- Restart Godot editor after building
- Some changes may require full editor restart

## Documentation

All technical documentation is in the `documentation/` folder:

- **QUICK_REFERENCE.md** - Copy-paste code snippets for common tasks
- **GDEXT_PATTERNS.md** - Detailed Rust/Godot integration patterns with examples
- **GODOT_4_5_REFERENCE.md** - Godot 4.5 features and API reference
- **PROJECT_CONVENTIONS.md** - Coding standards and best practices
- **COMMANDS.md** - Complete command reference

### External Resources

- [Godot 4.5 Documentation](https://docs.godotengine.org/en/stable/)
- [gdext Book](https://godot-rust.github.io/book/index.html)
- [gdext API Docs](https://godot-rust.github.io/docs/gdext/)
- [gdext Demo Projects](https://github.com/godot-rust/demo-projects)

## Integration Points

### Rust → Godot

```rust
// Register a class with Godot
#[derive(GodotClass)]
#[class(base=Node)]
pub struct MyNode {
    base: Base<Node>,

    #[export]          // Visible in Godot editor
    pub my_property: f32,
}

#[godot_api]
impl MyNode {
    #[func]            // Callable from GDScript
    pub fn my_method(&self) { }

    #[signal]          // Godot signal
    fn my_signal();
}
```

### Godot → Rust

```gdscript
# In GDScript
var my_node = MyNode.new()
my_node.my_method()
my_node.my_signal.connect(_on_my_signal)
my_node.my_property = 42.0
```

## Known Limitations

### gdext

- **Hot Reloading:** Limited support, often requires editor restart
- **Async/Await:** Not directly supported, use Godot's coroutines
- **Error Handling:** Panics in Rust can crash Godot - always handle errors
- **Thread Safety:** Godot is not thread-safe - use deferred calls for cross-thread communication

### Godot 4.5

- **Breaking Changes:** 4.x is incompatible with 3.x projects
- **First Load:** May be slow due to shader compilation
- **Mobile:** Export templates may need separate download

## Next Steps

After setup:

1. Create your first Rust node class (see `documentation/QUICK_REFERENCE.md`)
2. Test loading in Godot editor
3. Set up project structure for multiple modules
4. Review `documentation/PROJECT_CONVENTIONS.md` for coding standards
5. Explore examples in `documentation/GDEXT_PATTERNS.md`

## License

[Add your license here]

## Contributing

[Add contribution guidelines here]
