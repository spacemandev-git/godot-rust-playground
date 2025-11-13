# Quick Reference - gdext Patterns

## Common Code Snippets

### Basic Node Class

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct MyNode {
    base: Base<Node>,

    #[export]
    pub my_property: f32,
}

#[godot_api]
impl INode for MyNode {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            my_property: 0.0,
        }
    }

    fn ready(&mut self) {
        godot_print!("MyNode ready");
    }
}

#[godot_api]
impl MyNode {
    #[func]
    pub fn my_function(&self) {
        godot_print!("Function called");
    }
}
```

### 2D Character Controller

```rust
use godot::prelude::*;
use godot::engine::Input;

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

    fn physics_process(&mut self, _delta: f64) {
        let input = Input::singleton();
        let mut velocity = Vector2::ZERO;

        if input.is_action_pressed("move_right".into()) {
            velocity.x += 1.0;
        }
        if input.is_action_pressed("move_left".into()) {
            velocity.x -= 1.0;
        }

        if velocity.length() > 0.0 {
            velocity = velocity.normalized() * self.speed;
        }

        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();
    }
}
```

### Signal Definition and Emission

```rust
#[godot_api]
impl MyNode {
    #[signal]
    fn my_signal();

    #[signal]
    fn value_changed(old_value: i32, new_value: i32);

    #[func]
    pub fn trigger_signal(&mut self) {
        self.base_mut().emit_signal("my_signal".into(), &[]);
    }

    #[func]
    pub fn update_value(&mut self, new_value: i32) {
        let old = self.value;
        self.value = new_value;

        self.base_mut().emit_signal(
            "value_changed".into(),
            &[old.to_variant(), new_value.to_variant()]
        );
    }
}
```

### Loading and Instantiating Scenes

```rust
use godot::prelude::*;

#[godot_api]
impl GameManager {
    #[func]
    fn spawn_enemy(&mut self) {
        // Load scene
        if let Some(scene) = load::<PackedScene>("res://enemy.tscn") {
            // Instantiate
            if let Some(instance) = scene.instantiate_as::<Node2D>() {
                // Add to scene tree
                self.base_mut().add_child(instance.upcast());
            }
        }
    }
}
```

### Getting Child Nodes

```rust
#[godot_api]
impl INode for MyNode {
    fn ready(&mut self) {
        // Get child by name
        if let Some(sprite) = self.base().get_node_as::<Sprite2D>("Sprite") {
            godot_print!("Found sprite: {}", sprite.get_name());
        }

        // Get all children
        let children = self.base().get_children();
        godot_print!("Child count: {}", children.len());
    }
}
```

### Timer Setup

```rust
use godot::engine::Timer;

#[godot_api]
impl INode for MyNode {
    fn ready(&mut self) {
        let mut timer = Timer::new_alloc();
        timer.set_wait_time(1.0);
        timer.set_autostart(true);

        // Connect to callback
        timer.connect(
            "timeout".into(),
            self.base().callable("on_timer_timeout")
        );

        self.base_mut().add_child(timer.upcast());
    }
}

#[godot_api]
impl MyNode {
    #[func]
    fn on_timer_timeout(&mut self) {
        godot_print!("Timer timeout!");
    }
}
```

### Input Handling

```rust
use godot::engine::{Input, InputEvent, InputEventKey};

#[godot_api]
impl INode for MyNode {
    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if let Ok(key_event) = event.try_cast::<InputEventKey>() {
            if key_event.is_pressed() {
                let keycode = key_event.get_keycode();
                godot_print!("Key pressed: {:?}", keycode);
            }
        }
    }
}
```

### Custom Resource

```rust
#[derive(GodotClass)]
#[class(base=Resource)]
pub struct ItemData {
    base: Base<Resource>,

    #[export]
    pub name: GString,

    #[export]
    pub value: i32,
}

#[godot_api]
impl IResource for ItemData {
    fn init(base: Base<Resource>) -> Self {
        Self {
            base,
            name: "Item".into(),
            value: 0,
        }
    }
}
```

### Safe Node Reference Pattern

```rust
pub struct GameManager {
    base: Base<Node>,
    player_path: NodePath,
    player: Option<Gd<Node>>,
}

#[godot_api]
impl INode for GameManager {
    fn ready(&mut self) {
        // Cache node reference
        self.player = self.base().get_node_as::<Node>(
            self.player_path.clone()
        );
    }

    fn process(&mut self, _delta: f64) {
        // Safely use cached reference
        if let Some(player) = &self.player {
            if player.is_instance_valid() {
                // Use player
            } else {
                // Node was freed
                self.player = None;
            }
        }
    }
}
```

## Common Patterns

### Error Handling

```rust
// Internal Result-based method
fn try_load(&self, path: &str) -> Result<Gd<Node>, String> {
    let scene = load::<PackedScene>(path)
        .ok_or_else(|| format!("Scene not found: {}", path))?;

    let instance = scene.instantiate_as::<Node>()
        .ok_or_else(|| "Failed to instance".to_string())?;

    Ok(instance)
}

// GDScript-facing wrapper
#[func]
pub fn safe_load(&mut self, path: GString) -> bool {
    match self.try_load(&path.to_string()) {
        Ok(node) => {
            self.base_mut().add_child(node.upcast());
            true
        }
        Err(e) => {
            godot_error!("Load failed: {}", e);
            false
        }
    }
}
```

### Deferred Execution

```rust
#[func]
pub fn delete_node(&mut self, node: Gd<Node>) {
    // Queue for deletion (safe, deferred)
    node.queue_free();
}

#[func]
pub fn call_deferred_method(&mut self) {
    // Call method on next frame
    self.base_mut().call_deferred(
        "my_method".into(),
        &[]
    );
}
```

## Godot Types Reference

### Common Vectors

```rust
// 2D Vector
let v2 = Vector2::new(1.0, 2.0);
let zero = Vector2::ZERO;
let up = Vector2::UP;  // (0, -1)

// 3D Vector
let v3 = Vector3::new(1.0, 2.0, 3.0);
let zero = Vector3::ZERO;
let up = Vector3::UP;  // (0, 1, 0)
```

### Colors

```rust
let red = Color::from_rgb(1.0, 0.0, 0.0);
let transparent = Color::from_rgba(1.0, 1.0, 1.0, 0.5);
```

### Transforms

```rust
// 2D Transform
let mut transform = Transform2D::IDENTITY;
transform = transform.translated(Vector2::new(10.0, 0.0));
transform = transform.rotated(45.0_f32.to_radians());

// 3D Transform
let mut transform = Transform3D::IDENTITY;
transform = transform.translated(Vector3::new(10.0, 0.0, 0.0));
```

### Strings

```rust
// GString (Godot string)
let gstring: GString = "Hello".into();
let rust_string = gstring.to_string();

// StringName (optimized for Godot internal use)
let name: StringName = "node_name".into();
```

## Debugging

```rust
// Print to Godot console
godot_print!("Value: {}", value);
godot_warn!("Warning message");
godot_error!("Error: {}", error);

// Assertions
assert!(condition, "Assertion message");
debug_assert!(condition);  // Only in debug builds
```

## Build Commands

```bash
# Debug build (fast compilation)
cargo build

# Release build (optimized)
cargo build --release

# Check without building
cargo check

# Format code
cargo fmt

# Lint
cargo clippy

# Run tests
cargo test
```

## Module Organization Template

```rust
// lib.rs
pub mod nodes;
pub mod resources;
pub mod systems;
pub mod utils;

pub use nodes::*;
pub use resources::*;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {
    fn on_level_init(level: InitLevel) {
        if level == InitLevel::Scene {
            godot_print!("Extension initialized");
        }
    }
}
```

## Performance Tips

```rust
// Cache node references
pub struct Manager {
    cached_node: Option<Gd<Node>>,
}

// Pre-allocate collections
let mut items = Vec::with_capacity(100);

// Use references to avoid clones
fn process(&self, data: &[Item]) {
    // Process without copying
}

// Avoid allocations in hot paths
fn physics_process(&mut self, delta: f64) {
    // No String allocations, godot_print!, etc.
}
```

## Common Base Classes

- `Node` - Base for all scene tree nodes
- `Node2D` - 2D nodes with position/rotation/scale
- `Node3D` - 3D nodes with Transform3D
- `CharacterBody2D/3D` - Character controller
- `RigidBody2D/3D` - Physics body
- `Area2D/3D` - Trigger volumes
- `Control` - UI elements
- `Resource` - Data-only resources

## Exported Property Types

```rust
// Basic types
#[export] pub value: i32;
#[export] pub speed: f32;
#[export] pub enabled: bool;

// Godot types
#[export] pub position: Vector2;
#[export] pub color: Color;

// Strings
#[export] pub name: GString;

// Node paths (for editor node picker)
#[export] pub target_path: NodePath;

// Resources
#[export] pub scene: Option<Gd<PackedScene>>;
#[export] pub texture: Option<Gd<Texture2D>>;
```
