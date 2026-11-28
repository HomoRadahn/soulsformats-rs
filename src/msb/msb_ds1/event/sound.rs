/// Area based music or sound effect
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sound {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    /// Category of the sound
    pub sound_type: i32,
    /// ID of the sound in the `FSB` files
    pub sound_id: i32
}