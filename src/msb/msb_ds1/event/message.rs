/// Pre-placed message
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Message {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    /// FMG text ID to display
    pub message_id: i16,
    pub unk_t02: i16,
    /// If the message requires Seek Guidance to see
    pub hidden: bool
}