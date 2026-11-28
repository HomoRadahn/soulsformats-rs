/// A fixed point light.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Light {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    pub point_light_id: i32
}