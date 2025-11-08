use godot::prelude::*;
use godot::classes::{RefCounted, IRefCounted};

#[derive(GodotClass)]
#[class(base=RefCounted)]
struct Calculator {
    base: Base<RefCounted>,
}

#[godot_api]
impl IRefCounted for Calculator {
    fn init(base: Base<RefCounted>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl Calculator {
    #[func]
    fn add(&self, a: f64, b: f64) -> f64 {
        a + b
    }

    #[func]
    fn sub(&self, a: f64, b: f64) -> f64 {
        a - b
    }
}
