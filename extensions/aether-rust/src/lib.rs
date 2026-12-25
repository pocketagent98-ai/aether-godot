use godot::prelude::*;
struct AetherRustExtension;
#[gdextension] unsafe impl ExtensionLibrary for AetherRustExtension {}
#[derive(GodotClass)]
#[class(init, base=RefCounted)]
pub struct AetherGeometryProbe { base: Base<RefCounted> }
#[godot_api]
impl AetherGeometryProbe {
    #[func] fn cuboid_volume(&self, x:f64, y:f64, z:f64)->f64 { aether_geometry::cuboid_volume(x,y,z).unwrap_or(-1.0) }
    #[func] fn bridge_name(&self)->GString { "Aether Rust Geometry Bridge".into() }
    #[func] fn solidcraft_integration_id(&self)->GString { aether_solidcraft::integration_id().into() }
}
