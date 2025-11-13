// Main library entry point for playground-crate
//
// This file registers the GDExtension with Godot and re-exports all public types.

use godot::prelude::*;

// Module declarations
// Uncomment as you add modules:
// pub mod nodes;
// pub mod resources;
// pub mod systems;
// pub mod utils;

// Re-export public types for convenience
// pub use nodes::*;
// pub use resources::*;

/// GDExtension initialization entry point.
///
/// This struct is required by gdext to initialize the extension.
/// Godot calls these methods during extension lifecycle.
struct PlaygroundExtension;

#[gdextension]
unsafe impl ExtensionLibrary for PlaygroundExtension {
    /// Called when the extension is initialized.
    ///
    /// This is where you would register custom classes, initialize global state,
    /// or perform any setup required before Godot starts using the extension.
    fn on_level_init(level: InitLevel) {
        if level == InitLevel::Scene {
            // Scene-level initialization
            // This is where most game logic initialization happens
            godot_print!("playground-crate extension initialized (Scene level)");
        }
    }

    /// Called when the extension is deinitialized.
    ///
    /// Clean up any global resources here.
    fn on_level_deinit(level: InitLevel) {
        if level == InitLevel::Scene {
            godot_print!("playground-crate extension deinitialized");
        }
    }
}
