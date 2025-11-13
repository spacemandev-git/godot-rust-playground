# Project Conventions for playground

## Overview

This document defines the coding standards, naming conventions, and organizational patterns for the playground Godot + Rust project.

## Rust Code Conventions

### Module Organization

```
playground-crate/
├── src/
│   ├── lib.rs              # Extension initialization, re-exports
│   ├── nodes/              # Godot node classes
│   │   ├── mod.rs
│   │   ├── player.rs
│   │   ├── enemy.rs
│   │   └── ...
│   ├── resources/          # Custom Godot resources
│   │   ├── mod.rs
│   │   ├── weapon_data.rs
│   │   └── ...
│   ├── systems/            # Game systems (non-node logic)
│   │   ├── mod.rs
│   │   ├── inventory.rs
│   │   └── ...
│   └── utils/              # Utility functions and helpers
│       ├── mod.rs
│       └── math.rs
```

### Naming Conventions

#### Rust Code

- **Structs**: PascalCase (e.g., `PlayerController`, `WeaponData`)
- **Functions**: snake_case (e.g., `calculate_damage`, `get_position`)
- **Constants**: SCREAMING_SNAKE_CASE (e.g., `MAX_HEALTH`, `DEFAULT_SPEED`)
- **Modules**: snake_case (e.g., `player`, `weapon_data`)
- **Godot-exposed methods**: snake_case to match GDScript conventions

#### Godot Side

- **Node names**: PascalCase (e.g., `Player`, `MainCamera`)
- **Scene files**: snake_case.tscn (e.g., `player.tscn`, `main_level.tscn`)
- **Script files**: snake_case.gd (e.g., `player_ui.gd`)
- **Resource files**: snake_case.tres (e.g., `sword_stats.tres`)
- **Actions**: snake_case (e.g., `move_left`, `jump`, `fire_weapon`)

### Code Style

#### Formatting

- Use `rustfmt` with default settings
- Maximum line length: 100 characters
- Use 4-space indentation (Rust default)

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check
```

#### Imports

Group imports in the following order:
1. External crates (godot)
2. Standard library
3. Internal modules

```rust
use godot::prelude::*;
use godot::engine::{Input, Timer};

use std::collections::HashMap;

use crate::systems::inventory::Inventory;
use crate::utils::math::lerp;
```

#### Documentation

All public items must have documentation comments:

```rust
/// Represents a player character in the game.
///
/// This node handles player input, movement, and basic interactions.
/// It should be attached to a CharacterBody2D in the scene tree.
#[derive(GodotClass)]
#[class(base=CharacterBody2D)]
pub struct Player {
    base: Base<CharacterBody2D>,

    /// Movement speed in pixels per second
    speed: f32,
}

/// Calculates damage after applying defense modifiers.
///
/// # Arguments
/// * `base_damage` - Raw damage value before modifiers
/// * `defense` - Target's defense stat (0.0 to 1.0)
///
/// # Returns
/// Final damage value (never negative)
#[func]
pub fn calculate_damage(&self, base_damage: f32, defense: f32) -> f32 {
    (base_damage * (1.0 - defense.clamp(0.0, 1.0))).max(0.0)
}
```

#### Error Handling

- Use `Result<T, E>` for fallible operations
- Log errors with `godot_error!()` or `godot_warn!()`
- Never panic in production code paths
- Provide meaningful error messages

```rust
fn load_game_state(&mut self, path: &str) -> Result<GameState, String> {
    let file = FileAccess::open(path.into(), FileAccess::READ)
        .ok_or_else(|| format!("Failed to open file: {}", path))?;

    let json_str = file.get_as_text().to_string();

    serde_json::from_str(&json_str)
        .map_err(|e| format!("Failed to parse game state: {}", e))
}

#[func]
pub fn safe_load_game(&mut self, path: GString) -> bool {
    match self.load_game_state(&path.to_string()) {
        Ok(state) => {
            self.apply_state(state);
            godot_print!("Game loaded successfully");
            true
        }
        Err(e) => {
            godot_error!("Failed to load game: {}", e);
            false
        }
    }
}
```

### Type Usage

#### Godot Types

Prefer Godot types for data that crosses the Rust/Godot boundary:

```rust
// Good: Uses Godot types
#[export]
pub position: Vector2,
#[export]
pub color: Color,
#[export]
pub path: NodePath,

// Avoid: Rust types for exported properties
// These won't serialize correctly or show in editor
pub position: (f32, f32),  // Use Vector2 instead
pub color: [f32; 4],       // Use Color instead
```

#### Rust Types

Use Rust types for internal logic:

```rust
pub struct InventorySystem {
    base: Base<Node>,

    // Rust types for internal data
    items: HashMap<String, i32>,
    equipped_weapon: Option<WeaponId>,
    stats: PlayerStats,
}
```

### Signal Patterns

Define signals clearly and emit with proper parameters:

```rust
#[godot_api]
impl Player {
    /// Emitted when player health changes
    #[signal]
    fn health_changed(old_value: i32, new_value: i32);

    /// Emitted when player dies
    #[signal]
    fn died();

    #[func]
    fn take_damage(&mut self, amount: i32) {
        let old_health = self.health;
        self.health = (self.health - amount).max(0);

        self.base_mut().emit_signal(
            "health_changed".into(),
            &[old_health.to_variant(), self.health.to_variant()]
        );

        if self.health == 0 {
            self.base_mut().emit_signal("died".into(), &[]);
        }
    }
}
```

## Godot Project Conventions

### Scene Organization

```
scenes/
├── characters/
│   ├── player.tscn
│   ├── enemy_melee.tscn
│   └── enemy_ranged.tscn
├── levels/
│   ├── level_01.tscn
│   ├── level_02.tscn
│   └── test_scene.tscn
├── ui/
│   ├── main_menu.tscn
│   ├── hud.tscn
│   └── pause_menu.tscn
├── props/
│   ├── crate.tscn
│   └── barrel.tscn
└── effects/
    ├── explosion.tscn
    └── blood_splatter.tscn
```

### Resource Organization

```
resources/
├── weapons/
│   ├── sword.tres
│   └── bow.tres
├── materials/
│   ├── player_material.tres
│   └── ground_material.tres
└── themes/
    └── main_theme.tres
```

### Asset Organization

```
assets/
├── textures/
│   ├── characters/
│   │   ├── player.png
│   │   └── enemy.png
│   ├── environment/
│   │   └── tileset.png
│   └── ui/
│       └── icons.png
├── models/
│   ├── characters/
│   └── props/
├── audio/
│   ├── music/
│   ├── sfx/
│   └── voice/
└── fonts/
    └── main_font.ttf
```

### Node Naming in Scenes

Use descriptive, hierarchical names:

```
Player (Root: CharacterBody2D)
├── Sprite (Sprite2D)
├── CollisionShape (CollisionShape2D)
├── Camera (Camera2D)
├── AnimationPlayer
└── Components
    ├── HealthComponent (Node)
    ├── WeaponComponent (Node)
    └── InventoryComponent (Node)
```

### Autoload/Singleton Pattern

Define global singletons in Project Settings > Autoload:

- `GameManager` - Overall game state
- `AudioManager` - Audio playback
- `SaveManager` - Save/load system
- `EventBus` - Global event system

## Git Conventions

### Commit Messages

Follow conventional commits format:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting)
- `refactor`: Code refactoring
- `test`: Test changes
- `chore`: Build/tooling changes

Examples:
```
feat(player): add double jump ability

Implements double jump with configurable jump count.
Players can now jump while in air once.

Closes #123

---

fix(enemy): correct pathfinding on slopes

Enemies were getting stuck on steep slopes due to
incorrect normal calculation.

---

docs(gdext): add signal usage examples
```

### Branch Naming

- `main` - Stable, production-ready code
- `develop` - Integration branch for features
- `feature/feature-name` - New features
- `fix/bug-name` - Bug fixes
- `docs/doc-name` - Documentation updates
- `refactor/refactor-name` - Code refactoring

### .gitignore

Already in place, but ensure these are ignored:

```gitignore
# Godot
.godot/
.import/
*.translation

# Rust
/playground-crate/target/
/playground-crate/Cargo.lock  # Only for binaries, keep for libs

# IDE
.vscode/
.idea/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Build artifacts
*.dylib
*.so
*.dll
*.pdb
```

## Testing Strategy

### Rust Unit Tests

Place tests in same file as implementation:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_damage() {
        let damage = calculate_damage(100.0, 0.5);
        assert_eq!(damage, 50.0);
    }

    #[test]
    fn test_damage_never_negative() {
        let damage = calculate_damage(100.0, 1.5);
        assert_eq!(damage, 0.0);
    }
}
```

### Integration Tests

Create test scenes in Godot:

```
scenes/tests/
├── test_player_movement.tscn
├── test_combat_system.tscn
└── test_ui_interaction.tscn
```

### Performance Testing

- Profile with Godot's built-in profiler
- Test on target hardware (especially mobile)
- Monitor frame time and memory usage

## Build Configuration

### Debug vs Release

```toml
[profile.dev]
opt-level = 0  # No optimization, fast compilation

[profile.release]
opt-level = 3  # Full optimization
lto = true     # Link-time optimization
codegen-units = 1  # Better optimization, slower build
```

### Platform-Specific

```toml
[target.'cfg(target_os = "windows")'.dependencies]
# Windows-specific deps

[target.'cfg(target_os = "macos")'.dependencies]
# macOS-specific deps

[target.'cfg(target_os = "linux")'.dependencies]
# Linux-specific deps
```

## Performance Guidelines

### Optimization Priorities

1. **Correctness first**: Make it work
2. **Profile**: Measure before optimizing
3. **Optimize hot paths**: Focus on code that runs often
4. **Cache when appropriate**: Don't repeat expensive operations

### Common Optimizations

```rust
// Cache node references (don't call get_node every frame)
pub struct GameManager {
    player: Option<Gd<Node>>,  // Cache in ready()
}

// Pre-allocate collections
let mut items = Vec::with_capacity(100);

// Use references to avoid clones
fn process_items(&self, items: &[Item]) {  // Reference, not owned
    // ...
}

// Avoid allocations in hot paths
fn physics_process(&mut self, delta: f64) {
    // Avoid String allocations, godot_print!, etc.
    // Cache any strings needed
}
```

### Memory Management

- Prefer stack allocation for small, short-lived data
- Use `Vec` for dynamic arrays, pre-allocate when size is known
- Avoid cloning large structures
- Use `Rc`/`Arc` only when necessary
- Let Godot manage node memory (via `Gd<T>`)

## Code Review Checklist

Before submitting code:

- [ ] Compiles without warnings (`cargo build`)
- [ ] Formatted (`cargo fmt`)
- [ ] No clippy warnings (`cargo clippy`)
- [ ] Tests pass (`cargo test`)
- [ ] Documented (public items have doc comments)
- [ ] Godot integration tested (run in editor)
- [ ] No `unwrap()` or `expect()` in production paths
- [ ] Error cases handled gracefully
- [ ] Signals documented and properly emitted
- [ ] Exported properties have sensible defaults
- [ ] Commit message follows conventions

## Development Environment

### Required Tools

- Rust 1.85+ (for edition 2024)
- Godot 4.5
- `cargo-watch` (optional, for auto-rebuild)
- `rust-analyzer` (LSP for IDE support)

### Recommended IDE Setup

#### VS Code
- Extensions: rust-analyzer, CodeLLDB, Godot Tools
- Configure rust-analyzer for cdylib crates

#### RustRover / IntelliJ
- Rust plugin
- Godot plugin (if available)

### Build Script

Consider creating build scripts:

```bash
#!/bin/bash
# build.sh - Build Rust crate and notify Godot

cd playground-crate
cargo build --release

if [ $? -eq 0 ]; then
    echo "Build successful"
    # Optionally: copy to Godot project location
else
    echo "Build failed"
    exit 1
fi
```

## Troubleshooting Common Issues

### Extension Not Loading

1. Check .gdextension file exists and has correct paths
2. Verify library file exists at specified path
3. Check Godot console for error messages
4. Ensure library architecture matches Godot (x86_64)

### Compilation Errors

1. Update gdext: `cargo update`
2. Clean build: `cargo clean && cargo build`
3. Check Rust version: `rustc --version`
4. Verify edition 2024 support

### Runtime Crashes

1. Check for panics in Rust code
2. Enable backtraces: `RUST_BACKTRACE=1`
3. Use debug build for better error messages
4. Validate all node references before use

### Performance Issues

1. Profile with Godot profiler
2. Check for allocation in hot paths
3. Verify cached node references
4. Use `cargo build --release` for final testing

## Additional Notes

- Keep Rust code in sync with Godot scenes
- Document any non-obvious Rust/Godot interactions
- Prefer composition over deep inheritance
- Use signals for loose coupling
- Test on target platform early and often
- Keep dependencies minimal and up-to-date
- Follow Rust API guidelines: https://rust-lang.github.io/api-guidelines/
