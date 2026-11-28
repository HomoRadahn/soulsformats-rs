use crate::io::Vector3;

/// Dynamic prop
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub name: String,
    /// Collision that loads the object
    pub collision_name: String,
    pub break_term: i8,
    pub net_sync_type: i8,
    pub initial_anim_id: i16,
    pub unk_t0e: i16,
    pub unk_t10: i32,
    /// Model name, corresponding to entry in [`Models`]
    pub model_name: String,
    /// A path to a .sib file, presumed to be a kind of editor placeholder
    pub sib_path: String,
    /// Position
    pub position: Vector3,
    /// Rotation in degrees
    pub rotation: Vector3,
    /// Scale
    pub scale: Vector3,
    /// Controls when the part is visible
    pub draw_groups: [u32; 4],
    /// Controls when the part is visible
    pub display_groups: [u32; 4],
    /// Identifies the part in external files
    pub entity_id: i32,
    pub light_id: u8,
    pub fog_id: u8,
    pub scatter_id: u8,
    pub lens_flare_id: u8,
    pub shadow_id: u8,
    pub dof_id: u8,
    pub tone_map_id: u8,
    pub tone_correct_id: u8,
    pub lantern_id: u8,
    pub lod_param_id: u8,
    pub is_shadow_source: u8,
    pub is_shadow_destination: u8,
    pub is_shadow_only: u8,
    pub draw_by_reflect_camera: u8,
    pub draw_only_reflect_camera: u8,
    pub use_depth_bias_float: u8,
    pub disable_point_light_effect: u8
}

impl Default for Object {
    fn default() -> Self {
        Self { 
                name: "oXXXX_XXXX".to_string(),
                scale: Vector3 { x: 1.0, y: 1.0, z: 1.0 },
                draw_groups: [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF],
                display_groups: [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF],
                model_name: Default::default(),
                sib_path: Default::default(),
                position: Default::default(),
                rotation: Default::default(),
                entity_id: -1,
                light_id: Default::default(),
                fog_id: Default::default(),
                scatter_id: Default::default(),
                lens_flare_id: Default::default(),
                shadow_id: Default::default(),
                dof_id: Default::default(),
                tone_map_id: Default::default(),
                tone_correct_id: Default::default(),
                lantern_id: Default::default(),
                lod_param_id: Default::default(),
                is_shadow_source: Default::default(),
                is_shadow_destination: Default::default(),
                is_shadow_only: Default::default(),
                draw_by_reflect_camera: Default::default(),
                draw_only_reflect_camera: Default::default(),
                use_depth_bias_float: Default::default(),
                disable_point_light_effect: Default::default(),
                collision_name: Default::default(),
                break_term: Default::default(),
                net_sync_type: Default::default(),
                initial_anim_id: Default::default(),
                unk_t0e: Default::default(),
                unk_t10: Default::default(),
            }
    }
}