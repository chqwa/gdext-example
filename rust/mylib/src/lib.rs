use godot::prelude::*;

mod calculator;

struct MyExtension;

#[gdextension]
unsafe impl ExtensionLibrary for MyExtension {}
