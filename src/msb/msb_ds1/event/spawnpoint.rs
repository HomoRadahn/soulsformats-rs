#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnPoint {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    /// Point to which the SpawnPoint points
    pub spawn_point_name: String
}