# gdext Patterns and Best Practices

## Core Patterns (gdext 0.1+ API)

### 1. Basic Class Registration

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct MyNode {
    base: Base<Node>,

    // Private Rust fields
    counter: i32,

    // Fields that can be set from GDScript
    #[export]
    pub speed: f32,
}

#[godot_api]
impl INode for MyNode {
    // Initialize with default values
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            counter: 0,
            speed: 10.0,
        }
    }

    // Called when node enters scene tree
    fn ready(&mut self) {
        godot_print!("MyNode is ready!");
    }

    // Called every frame (delta is time since last frame)
    fn process(&mut self, delta: f64) {
        self.counter += 1;
    }
}

#[godot_api]
impl MyNode {
    // Method callable from GDScript
    #[func]
    pub fn get_counter(&self) -> i32 {
        self.counter
    }

    #[func]
    pub fn reset_counter(&mut self) {
        self.counter = 0;
    }
}
```

### 2. Working with Base Class

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct Player {
    base: Base<Node3D>,
    velocity: Vector3,
}

#[godot_api]
impl INode3D for Player {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            velocity: Vector3::ZERO,
        }
    }

    fn process(&mut self, delta: f64) {
        // Access base class methods
        let mut pos = self.base().get_position();
        pos += self.velocity * delta as f32;
        self.base_mut().set_position(pos);
    }
}

#[godot_api]
impl Player {
    // Convert to Gd<Node3D> for passing to Godot
    #[func]
    fn get_parent_node(&self) -> Option<Gd<Node>> {
        self.base().get_parent()
    }
}
```

### 3. Signals

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct Enemy {
    base: Base<Node>,
    health: i32,
}

#[godot_api]
impl INode for Enemy {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            health: 100,
        }
    }
}

#[godot_api]
impl Enemy {
    // Define signal (emitted when health reaches zero)
    #[signal]
    fn died();

    // Define signal with parameters
    #[signal]
    fn health_changed(old_health: i32, new_health: i32);

    #[func]
    fn take_damage(&mut self, amount: i32) {
        let old_health = self.health;
        self.health -= amount;

        // Emit signal with parameters
        self.base_mut().emit_signal(
            "health_changed".into(),
            &[old_health.to_variant(), self.health.to_variant()]
        );

        if self.health <= 0 {
            // Emit signal without parameters
            self.base_mut().emit_signal("died".into(), &[]);
        }
    }
}
```

### 4. Exported Properties

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node2D)]
pub struct Weapon {
    base: Base<Node2D>,

    // Basic types
    #[export]
    pub damage: i32,

    #[export]
    pub fire_rate: f32,

    // Godot types
    #[export]
    pub projectile_speed: Vector2,

    // Enums (must be i32/i64 for export)
    #[export]
    pub weapon_type: i32,

    // Strings
    #[export]
    pub weapon_name: GString,

    // Node paths (for editor node selection)
    #[export]
    pub muzzle_position: NodePath,

    // Resources
    #[export]
    pub projectile_scene: Option<Gd<PackedScene>>,
}

#[godot_api]
impl INode2D for Weapon {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            damage: 10,
            fire_rate: 1.0,
            projectile_speed: Vector2::new(500.0, 0.0),
            weapon_type: 0,
            weapon_name: "Default Weapon".into(),
            muzzle_position: NodePath::default(),
            projectile_scene: None,
        }
    }
}
```

### 5. Node References and Scene Tree

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct GameManager {
    base: Base<Node>,

    // Store references to child nodes
    player: Option<Gd<Node>>,
}

#[godot_api]
impl INode for GameManager {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            player: None,
        }
    }

    fn ready(&mut self) {
        // Get child node by name
        self.player = self.base().get_node_as::<Node>("Player");

        if let Some(player) = &self.player {
            godot_print!("Found player: {}", player.get_name());
        }
    }
}

#[godot_api]
impl GameManager {
    #[func]
    fn spawn_enemy(&mut self, position: Vector3) {
        // Load scene
        let mut scene = load::<PackedScene>("res://scenes/enemy.tscn");

        // Instance scene
        if let Some(instance) = scene.instantiate_as::<Node3D>() {
            instance.set_position(position);

            // Add to scene tree
            self.base_mut().add_child(instance.upcast());
        }
    }

    #[func]
    fn get_all_enemies(&self) -> Array<Gd<Node>> {
        // Get all children
        let children = self.base().get_children();
        let mut enemies = Array::new();

        // Filter by name or type
        for child in children.iter_shared() {
            if child.get_name().to_string().starts_with("Enemy") {
                enemies.push(child);
            }
        }

        enemies
    }
}
```

### 6. Resource Loading

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct ResourceManager {
    base: Base<Node>,
}

#[godot_api]
impl INode for ResourceManager {
    fn init(base: Base<Node>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl ResourceManager {
    #[func]
    fn load_texture(&self, path: GString) -> Option<Gd<Texture2D>> {
        // Type-safe resource loading
        load::<Texture2D>(path.to_string())
    }

    #[func]
    fn load_scene(&self, path: GString) -> Option<Gd<PackedScene>> {
        load::<PackedScene>(path.to_string())
    }

    #[func]
    fn preload_resources(&mut self) {
        // Preload critical resources at startup
        let _player_scene = load::<PackedScene>("res://player.tscn");
        let _enemy_scene = load::<PackedScene>("res://enemy.tscn");

        godot_print!("Resources preloaded");
    }
}
```

### 7. Input Handling

```rust
use godot::prelude::*;
use godot::engine::Input;

#[derive(GodotClass)]
#[class(base=CharacterBody2D)]
pub struct PlayerController {
    base: Base<CharacterBody2D>,
    speed: f32,
}

#[godot_api]
impl ICharacterBody2D for PlayerController {
    fn init(base: Base<CharacterBody2D>) -> Self {
        Self {
            base,
            speed: 200.0,
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let input = Input::singleton();

        let mut velocity = Vector2::ZERO;

        // Check input actions (defined in Godot project settings)
        if input.is_action_pressed("move_right".into()) {
            velocity.x += 1.0;
        }
        if input.is_action_pressed("move_left".into()) {
            velocity.x -= 1.0;
        }
        if input.is_action_pressed("move_down".into()) {
            velocity.y += 1.0;
        }
        if input.is_action_pressed("move_up".into()) {
            velocity.y -= 1.0;
        }

        // Normalize diagonal movement
        if velocity.length() > 0.0 {
            velocity = velocity.normalized() * self.speed;
        }

        // Apply velocity
        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        // Handle specific input events
        if let Ok(key_event) = event.try_cast::<InputEventKey>() {
            if key_event.is_pressed() && key_event.get_keycode() == Key::ESCAPE {
                godot_print!("Escape pressed!");
            }
        }
    }
}
```

### 8. Timers and Callbacks

```rust
use godot::prelude::*;
use godot::engine::Timer;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct SpawnManager {
    base: Base<Node>,
    spawn_timer: Option<Gd<Timer>>,
}

#[godot_api]
impl INode for SpawnManager {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            spawn_timer: None,
        }
    }

    fn ready(&mut self) {
        // Create and configure timer
        let mut timer = Timer::new_alloc();
        timer.set_wait_time(2.0);
        timer.set_autostart(true);

        // Connect signal (note: must use callable)
        timer.connect(
            "timeout".into(),
            self.base().callable("on_spawn_timer_timeout")
        );

        // Add to scene tree
        self.base_mut().add_child(timer.clone().upcast());
        self.spawn_timer = Some(timer);
    }
}

#[godot_api]
impl SpawnManager {
    // Callback for timer signal
    #[func]
    fn on_spawn_timer_timeout(&mut self) {
        godot_print!("Time to spawn something!");
        self.spawn_enemy();
    }

    #[func]
    fn spawn_enemy(&mut self) {
        // Spawn logic here
    }
}
```

### 9. Error Handling

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct SafeLoader {
    base: Base<Node>,
}

#[godot_api]
impl INode for SafeLoader {
    fn init(base: Base<Node>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl SafeLoader {
    #[func]
    fn safe_load_scene(&mut self, path: GString) -> bool {
        match self.try_load_scene(&path) {
            Ok(_) => {
                godot_print!("Scene loaded successfully: {}", path);
                true
            }
            Err(e) => {
                godot_error!("Failed to load scene {}: {}", path, e);
                false
            }
        }
    }

    // Internal method using Result
    fn try_load_scene(&mut self, path: &GString) -> Result<Gd<Node>, String> {
        let scene = load::<PackedScene>(path.to_string())
            .ok_or_else(|| format!("Scene not found: {}", path))?;

        let instance = scene.instantiate_as::<Node>()
            .ok_or_else(|| "Failed to instance scene".to_string())?;

        self.base_mut().add_child(instance.clone().upcast());

        Ok(instance)
    }
}
```

### 10. Custom Resources

```rust
use godot::prelude::*;

// Custom resource type (stored in .tres files)
#[derive(GodotClass)]
#[class(base=Resource)]
pub struct WeaponData {
    base: Base<Resource>,

    #[export]
    pub damage: i32,

    #[export]
    pub fire_rate: f32,

    #[export]
    pub ammo_capacity: i32,
}

#[godot_api]
impl IResource for WeaponData {
    fn init(base: Base<Resource>) -> Self {
        Self {
            base,
            damage: 10,
            fire_rate: 1.0,
            ammo_capacity: 30,
        }
    }
}

// Using the custom resource
#[derive(GodotClass)]
#[class(base=Node)]
pub struct WeaponSystem {
    base: Base<Node>,

    #[export]
    pub weapon_data: Option<Gd<WeaponData>>,
}

#[godot_api]
impl INode for WeaponSystem {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            weapon_data: None,
        }
    }

    fn ready(&mut self) {
        if let Some(data) = &self.weapon_data {
            let data = data.bind();
            godot_print!("Weapon damage: {}", data.damage);
            godot_print!("Fire rate: {}", data.fire_rate);
        }
    }
}
```

## Best Practices

### Memory Management

1. **Use `Gd<T>` for Godot objects**: Never use raw pointers or `Box<T>` for Godot nodes
2. **Prefer `Option<Gd<T>>` for optional references**: Safely handle missing nodes
3. **Call `free()` explicitly when needed**: Though Godot usually handles cleanup
4. **Avoid circular references**: Can cause memory leaks

### Performance

1. **Cache node references**: Don't call `get_node()` every frame
2. **Use `physics_process` for physics**: More stable timestep
3. **Minimize allocations in hot paths**: Pre-allocate when possible
4. **Use `process` for non-physics updates**: Called every frame
5. **Profile before optimizing**: Use Godot's profiler

### Error Handling

1. **Never panic in production**: Use `Result` and log errors
2. **Validate inputs from GDScript**: Types can be incorrect
3. **Handle `None` cases**: Optional nodes may not exist
4. **Use `godot_error!()` for errors**: Shows in Godot console
5. **Fail gracefully**: Don't crash the game

### Code Organization

1. **One class per file**: Keep `lib.rs` minimal
2. **Group related functionality**: Use modules for subsystems
3. **Document public APIs**: Especially `#[func]` methods
4. **Use descriptive names**: Match Godot conventions
5. **Keep classes focused**: Single responsibility principle

### Godot Integration

1. **Follow Godot naming conventions**: snake_case for methods/signals
2. **Use Godot types where appropriate**: Vector3, Color, etc.
3. **Leverage signals**: Decouple systems
4. **Export critical properties**: Make them tweakable in editor
5. **Test in both editor and runtime**: Behavior can differ

## Common Pitfalls

1. **Forgetting `#[func]` attribute**: Methods won't be visible to GDScript
2. **Not calling `base()`/`base_mut()`**: Required to access inherited methods
3. **Holding `bind()` across await points**: Can deadlock
4. **Mutating during signals**: Can cause reentrancy issues
5. **Using unstable Rust features**: Edition 2024 may require nightly
6. **Not checking `is_instance_valid()`**: Nodes can be freed
7. **Accessing freed nodes**: Always validate before use
8. **Type mismatches in exports**: Godot may reject incompatible types

## gdext 0.1+ API Changes

Key differences from earlier versions:

1. **`Base<T>` replaces `base_field`**: More explicit base class handling
2. **`INode` traits**: Separate impl blocks for lifecycle methods
3. **`#[godot_api]` on impl blocks**: Required for all Godot-visible items
4. **`Gd<T>` smart pointer**: Replaces `Ref<T>` and `Instance<T>`
5. **Simplified signal emission**: Direct method calls
6. **Better type safety**: Stricter compile-time checks
7. **`to_variant()`**: Explicit conversion for signal parameters

## Debugging Tips

1. **Use `godot_print!()`**: Basic logging to Godot console
2. **Enable backtraces**: `RUST_BACKTRACE=1` environment variable
3. **Debug builds**: More informative error messages
4. **Check Godot output**: Many errors logged there
5. **Use `godot_warn!()` and `godot_error!()`**: Categorize log levels
6. **Attach debugger**: lldb/gdb work with Godot
7. **Test in isolation**: Create minimal test scenes
