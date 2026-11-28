use crate::io::Vector3;

/// Wind that affects particle effects. Most fields aren't understood yet
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wind {
    pub name: String,
    /// Should be unique
    pub event_id: i32,
    /// Part referenced
    pub part_name: String,
    /// Region referenced
    pub region_name: String,
    /// Identifier in external files
    pub entity_id: i32,
    pub wind_vec_min: Vector3,
    pub unk_t0c: f32,
    pub wind_vec_max: Vector3,
    pub unk_t1c: f32,
    pub wind_swing_cycle_0: f32,
    pub wind_swing_cycle_1: f32,
    pub wind_swing_cycle_2: f32,
    pub wind_swing_cycle_3: f32,
    pub wind_swing_pow_0: f32,
    pub wind_swing_pow_1: f32,
    pub wind_swing_pow_2: f32,
    pub wind_swing_pow_3: f32,
}