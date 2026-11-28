/// A fixed particle effect
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SFX {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    /// ID in `ffxbnd` files
    pub effect_id: i32
}