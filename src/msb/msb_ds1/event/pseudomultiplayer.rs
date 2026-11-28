/// A fake multiplayer session where you enter an NPC's world
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PseudoMultiplayer {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    /// The NPC whose world you're entering
    pub host_entity_id: i32,
    /// Set when inside the event's region, unset outside
    pub event_flag_id: i32,
    /// ID of an item used to trigger the event
    pub activate_goods_id: i32
}