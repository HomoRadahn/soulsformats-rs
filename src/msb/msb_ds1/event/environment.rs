/// Unknown purpose
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Environment {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    pub unk_t00: i32,
    pub unk_t04: f32,
    pub unk_t08: f32,
    pub unk_t0c: f32,
    pub unk_t10: f32,
    pub unk_t14: f32,
}