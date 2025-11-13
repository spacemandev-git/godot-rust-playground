# Godot 4.5 Reference Guide

## Key Differences from Godot 3.x

### Core Architecture Changes

1. **GDExtension vs GDNative**
   - Godot 4.x uses GDExtension system (replaces GDNative)
   - Better performance and integration
   - Different configuration format

2. **Vulkan Renderer**
   - Forward Plus renderer (default)
   - Forward Mobile renderer (optional)
   - Compatibility renderer (OpenGL-like, for older hardware)

3. **Node Renames and Changes**
   - `KinematicBody2D/3D` → `CharacterBody2D/3D`
   - `Position2D/3D` → `Marker2D/3D`
   - `YSort` → `CanvasGroup` with y_sort enabled
   - `Spatial` → `Node3D`
   - `StreamTexture` → `Texture2D`

4. **Signal Syntax**
   - New unified signal connection syntax
   - Signals are now properties
   - Typed signal parameters

## Godot 4.5 Node Hierarchy

### 2D Nodes

```
Node2D (Base for all 2D nodes)
├── CanvasItem (Rendering and input)
├── Sprite2D (Texture rendering)
├── AnimatedSprite2D (Frame animation)
├── CharacterBody2D (Character controller)
├── RigidBody2D (Physics body)
├── StaticBody2D (Static collision)
├── Area2D (Trigger volumes)
├── CollisionShape2D (Collision shapes)
├── Camera2D (2D camera)
├── ParallaxLayer (Parallax scrolling)
├── TileMap (Tile-based maps)
└── Light2D (2D lighting)
```

### 3D Nodes

```
Node3D (Base for all 3D nodes)
├── MeshInstance3D (3D mesh rendering)
├── CharacterBody3D (Character controller)
├── RigidBody3D (Physics body)
├── StaticBody3D (Static collision)
├── Area3D (Trigger volumes)
├── CollisionShape3D (Collision shapes)
├── Camera3D (3D camera)
├── DirectionalLight3D (Sun/moon lighting)
├── OmniLight3D (Point light)
├── SpotLight3D (Spotlight)
├── WorldEnvironment (Environment settings)
└── NavigationRegion3D (Navigation mesh)
```

### Control (UI) Nodes

```
Control (Base for all UI)
├── Container (Layout containers)
│   ├── VBoxContainer (Vertical layout)
│   ├── HBoxContainer (Horizontal layout)
│   ├── GridContainer (Grid layout)
│   ├── MarginContainer (Margins)
│   └── CenterContainer (Centering)
├── Button (Clickable button)
├── Label (Text display)
├── LineEdit (Single-line text input)
├── TextEdit (Multi-line text input)
├── RichTextLabel (Formatted text)
├── Panel (Background panel)
├── ColorRect (Colored rectangle)
├── TextureRect (Texture display)
├── ProgressBar (Progress indicator)
├── Slider (Value slider)
├── SpinBox (Numeric input)
└── TabContainer (Tabbed interface)
```

## CharacterBody2D/3D (New in Godot 4.x)

Replaces KinematicBody from Godot 3.x with improved API:

### Key Methods

```gdscript
# Move with collision detection
move_and_slide() -> bool

# Get/set velocity
get_velocity() -> Vector2/Vector3
set_velocity(velocity: Vector2/Vector3)

# Get slide collision info
get_slide_collision(index: int) -> KinematicCollision2D/3D
get_slide_collision_count() -> int

# Check if on floor/wall/ceiling
is_on_floor() -> bool
is_on_wall() -> bool
is_on_ceiling() -> bool

# Get floor normal and angle
get_floor_normal() -> Vector2/Vector3
get_floor_angle() -> float
```

### Properties

```gdscript
# Motion properties
velocity: Vector2/Vector3
motion_mode: MotionMode  # GROUNDED or FLOATING
up_direction: Vector2/Vector3
floor_stop_on_slope: bool
floor_constant_speed: bool
floor_max_angle: float
wall_min_slide_angle: float
```

### Example (Rust with gdext)

```rust
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=CharacterBody2D)]
pub struct Player {
    base: Base<CharacterBody2D>,
    speed: f32,
    jump_velocity: f32,
}

#[godot_api]
impl ICharacterBody2D for Player {
    fn init(base: Base<CharacterBody2D>) -> Self {
        Self {
            base,
            speed: 200.0,
            jump_velocity: -400.0,
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let mut velocity = self.base().get_velocity();

        // Apply gravity if not on floor
        if !self.base().is_on_floor() {
            velocity.y += 980.0 * delta as f32;
        }

        // Handle jump
        let input = Input::singleton();
        if input.is_action_just_pressed("jump".into()) && self.base().is_on_floor() {
            velocity.y = self.jump_velocity;
        }

        // Handle movement
        let mut direction = 0.0;
        if input.is_action_pressed("move_right".into()) {
            direction += 1.0;
        }
        if input.is_action_pressed("move_left".into()) {
            direction -= 1.0;
        }

        velocity.x = direction * self.speed;

        // Apply velocity
        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();
    }
}
```

## Physics Changes

### 2D Physics

1. **Physics Layers**: 32 layers for collision filtering
2. **One-way Collision**: Built-in support on StaticBody2D
3. **Physics Material**: Friction and bounce properties
4. **Collision Shapes**: Optimized shape system

### 3D Physics

1. **Jolt Physics Engine**: Optional (better performance)
2. **Default GodotPhysics3D**: Stable and reliable
3. **Improved Collision Detection**: More accurate
4. **Better Performance**: Optimized broadphase

## Rendering Features (Godot 4.5)

### Forward Plus Renderer

- **High-quality lighting**: Many lights with shadows
- **SDFGI**: Real-time global illumination
- **VolumetricFog**: Realistic fog effects
- **Screen-space effects**: SSR, SSAO, SSIL
- **Desktop-focused**: Best for PC/console

### Forward Mobile Renderer

- **Optimized for mobile**: Lower overhead
- **Fewer features**: No SDFGI, limited lights
- **Good performance**: Suitable for mobile devices

### Compatibility Renderer

- **OpenGL 3.3 equivalent**: Older hardware support
- **Limited features**: Basic rendering only
- **Widest compatibility**: Works on most devices

### Material System

```gdscript
# StandardMaterial3D properties
albedo_color: Color
albedo_texture: Texture2D
metallic: float (0.0 to 1.0)
roughness: float (0.0 to 1.0)
emission: Color
emission_energy: float
normal_map: Texture2D
```

## Shader Language (Godot Shading Language)

### Spatial Shaders (3D)

```glsl
shader_type spatial;

uniform sampler2D albedo_texture : source_color;
uniform float metallic : hint_range(0.0, 1.0) = 0.0;
uniform float roughness : hint_range(0.0, 1.0) = 0.5;

void fragment() {
    ALBEDO = texture(albedo_texture, UV).rgb;
    METALLIC = metallic;
    ROUGHNESS = roughness;
}
```

### Canvas Shaders (2D)

```glsl
shader_type canvas_item;

uniform vec4 tint_color : source_color = vec4(1.0);

void fragment() {
    vec4 tex = texture(TEXTURE, UV);
    COLOR = tex * tint_color;
}
```

## Animation System

### AnimationPlayer

- **Track types**: Value, Method Call, Bezier, Audio, Animation
- **Blending**: Smooth transitions between animations
- **Root motion**: Animation-driven movement

### AnimationTree

- **State machines**: Complex animation logic
- **Blend spaces**: Directional animation blending
- **IK**: Inverse kinematics support

## Networking

### MultiplayerAPI

- **High-level multiplayer**: RPC system
- **MultiplayerSpawner**: Automatic object spawning
- **MultiplayerSynchronizer**: Property synchronization

### ENetConnection

- **Low-level networking**: Direct ENet access
- **Reliable and unreliable**: Channel support
- **Compression**: Built-in compression options

## File System

### ResourceLoader

```gdscript
# Load resources
load("res://path/to/resource.tres")

# Load threaded
ResourceLoader.load_threaded_request("res://path")
ResourceLoader.load_threaded_get_status("res://path")
ResourceLoader.load_threaded_get("res://path")
```

### FileAccess

```gdscript
# Open file
var file = FileAccess.open("user://save.dat", FileAccess.WRITE)
file.store_string("Hello, World!")
file.close()

# Read file
file = FileAccess.open("user://save.dat", FileAccess.READ)
var content = file.get_as_text()
file.close()
```

## Input System

### InputMap

- **Actions**: Named input mappings
- **Multiple devices**: Keyboard, mouse, gamepad
- **Deadzone**: Configurable stick deadzone

### Input Singleton

```gdscript
# Check actions
Input.is_action_pressed("action_name")
Input.is_action_just_pressed("action_name")
Input.is_action_just_released("action_name")

# Get action strength (0.0 to 1.0)
Input.get_action_strength("action_name")

# Get axis (combining two actions)
Input.get_axis("negative_action", "positive_action")

# Get vector (combining four actions)
Input.get_vector("left", "right", "up", "down")
```

## Scene System

### PackedScene

```gdscript
# Load and instance
var scene = load("res://scenes/player.tscn")
var instance = scene.instantiate()
add_child(instance)

# Save scene at runtime
var packed = PackedScene.new()
packed.pack(node)
ResourceSaver.save(packed, "user://saved_scene.tscn")
```

### Node Management

```gdscript
# Find nodes
get_node("NodeName")
get_node_or_null("NodeName")
find_child("NodeName", recursive=true)
get_children()

# Tree operations
add_child(node)
remove_child(node)
queue_free()  # Deferred deletion

# Node state
is_inside_tree()
is_node_ready()
```

## GDScript 2.0 Features (for reference)

### Type Hints

```gdscript
var health: int = 100
var speed: float = 5.0
var player: CharacterBody2D

func get_damage() -> int:
    return 10
```

### Static Typing

```gdscript
# Inferred types
var position := Vector2(0, 0)  # Type inferred as Vector2
var name := "Player"            # Type inferred as String
```

### Lambdas

```gdscript
var numbers = [1, 2, 3, 4, 5]
var doubled = numbers.map(func(x): return x * 2)
```

### Await

```gdscript
await get_tree().create_timer(1.0).timeout
print("One second passed")
```

## Godot 4.5 Project Structure

```
project_root/
├── .godot/                # Generated files (don't commit)
├── addons/               # Editor plugins
├── assets/
│   ├── textures/
│   ├── models/
│   ├── audio/
│   └── fonts/
├── scenes/
│   ├── characters/
│   ├── levels/
│   └── ui/
├── scripts/
│   ├── autoload/         # Singleton scripts
│   └── components/
├── resources/            # Custom resources (.tres)
├── project.godot         # Project configuration
├── icon.svg             # Project icon
└── export_presets.cfg   # Export settings
```

## Export and Deployment

### Export Templates

- Download from Godot editor: Editor > Manage Export Templates
- Or download manually from godotengine.org/download
- Required for each platform

### Export Settings

```
Project > Export
- Select preset (Windows, Linux, macOS, Android, iOS, Web)
- Configure options (architecture, encryption, etc.)
- Export project
```

### Platform-Specific Notes

1. **Windows**: Requires export templates
2. **Linux**: May need to set executable permissions
3. **macOS**: Requires code signing for distribution
4. **Android**: Needs Android SDK, keystore for signing
5. **iOS**: Requires macOS, Xcode, Apple Developer account
6. **Web**: Exports to WebAssembly, needs web server

## Performance Optimization

### Profiling

- **Monitor**: Built-in performance monitor (View > Monitor)
- **Profiler**: Detailed profiling (Debug > Profiler)
- **Visual Profiler**: GPU profiling (Debug > Visual Profiler)

### Best Practices

1. **Object Pooling**: Reuse nodes instead of creating/destroying
2. **LOD**: Level of Detail for 3D models
3. **Occlusion Culling**: Hide objects not visible to camera
4. **Physics Layers**: Reduce unnecessary collision checks
5. **Texture Compression**: Use appropriate formats
6. **Batch Rendering**: Minimize draw calls
7. **Script Optimization**: Cache node references, avoid `get_node()` in loops

## Debugging

### Debug Tools

- **Remote Debug**: Connect to running game
- **Scene Tree**: Inspect node hierarchy at runtime
- **Debugger**: Breakpoints (GDScript only)
- **Network Profiler**: Monitor multiplayer traffic

### Logging

```gdscript
print("Normal message")
print_debug("Debug message")  # Includes stack trace
push_warning("Warning message")
push_error("Error message")
```

### Assert

```gdscript
assert(condition, "Error message if false")
```

## Common Gotchas

1. **Y-axis is down in 2D**: Positive Y goes down
2. **Z-axis is forward in 3D**: -Z is forward by default
3. **Units are in meters**: For 3D physics
4. **Pixel-perfect 2D**: Requires specific settings
5. **Node ready order**: Parents before children
6. **Signal connections**: Check they persist after scene reload
7. **Resource loading**: Avoid loading in `_process()`, very slow
8. **Float precision**: Can cause issues in large worlds

## Useful Godot 4.5 Classes

### Utility Classes

- `Vector2/Vector3`: Position, direction, velocity
- `Transform2D/Transform3D`: Position, rotation, scale combined
- `Quaternion`: Rotation (better than Euler angles)
- `AABB`: Axis-aligned bounding box
- `Rect2/Rect2i`: 2D rectangle
- `Color`: RGBA color
- `StringName`: Optimized string for Godot internals
- `NodePath`: Path to node in scene tree

### Manager Singletons

- `Engine`: Engine configuration and info
- `OS`: Operating system interface
- `Time`: Time utilities
- `Input`: Input handling
- `DisplayServer`: Window and display management
- `RenderingServer`: Low-level rendering (advanced)
- `PhysicsServer2D/3D`: Low-level physics (advanced)

## Additional Resources

- **Official Docs**: https://docs.godotengine.org/en/stable/
- **Class Reference**: https://docs.godotengine.org/en/stable/classes/
- **Tutorials**: https://docs.godotengine.org/en/stable/tutorials/
- **Community**: https://godotengine.org/community
- **Q&A**: https://ask.godotengine.org/
- **Discord**: https://discord.gg/godotengine
