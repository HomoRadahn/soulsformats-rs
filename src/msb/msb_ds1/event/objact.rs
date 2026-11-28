use std::io;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum StateType {
    #[default]
    Default,
    Door,
    Loop
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjAct {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    pub obj_act_entity_id: i32,
    /// The object controlled
    pub obj_act_part_name: String,
    /// ObjActParam row for this ObjAct
    pub obj_act_param_id: i16,
    pub obj_act_state: StateType,
    pub event_flag_id: i32
}

impl TryFrom<u8> for StateType {
    type Error = io::Error;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Default),
            1 => Ok(Self::Door),
            2 => Ok(Self::Loop),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid enum value",
            )),
        }
    }
}