/// A repeating enemy spawner.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Generator {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    pub max_num: u8,
    pub gen_type: i8,
    pub limit_num: i16,
    pub min_gen_num: i16,
    pub max_gen_num: i16,
    pub min_interval: f32,
    pub max_interval: f32,
    pub initial_spawn_count: u8,
    /// Points that enemies can be spawned at
    pub spawn_point_names: [String; 4],
    /// Enemies to be spawned
    pub spawn_part_names: [String; 32],
}