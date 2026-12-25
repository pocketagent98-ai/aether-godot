//! Aether facade over selected SolidCraft MIT OR Apache-2.0 libraries.
//! SolidCraft's desktop app, branding and artwork are not copied or bundled.
//! The kernel is built without its optional SolidCore backend in this initial CI profile.
pub fn integration_id() -> &'static str { "solidcraft-geom+sketch+kernel@58411e5f" }

#[cfg(test)]
mod tests {
    #[test]
    fn facade_has_stable_integration_identity() {
        assert!(super::integration_id().starts_with("solidcraft-"));
    }
}
