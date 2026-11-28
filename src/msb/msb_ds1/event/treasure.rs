/// An item that can be picked up
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Treasure {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    /// Part the treasure is attached to, such as a corpse
    pub treasure_part_name: String,
    /// Item lots granted when treasure if picked up. Only the first one appears to be functional.
    pub item_logs: [i32; 5],
    /// Changes the text of pickup prompt.
    pub in_chest: bool,
    /// If the treasure should be hidden by default
    pub start_disabled: bool,
}