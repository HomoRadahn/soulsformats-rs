use crate::io::Vector3;

/// Origin of the map
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapOffset {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    /// Position
    pub position: Vector3,
    /// Rotation
    pub rotation: f32
}