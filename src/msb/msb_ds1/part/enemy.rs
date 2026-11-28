use crate::io::Vector3;

/// Non-player characters
#[derive(Debug, Clone, PartialEq)]
pub struct Enemy {
    pub name: String,
    /// ID in `NpcThinkParam` for AI properties
    pub think_param_id: i32,
    /// ID in `NpcParam` for character properties
    pub npc_param_id: i32,
    /// ID of talk ESD used by the character
    pub talk_id: i32,
    pub point_move_type: u8,
    pub platoon_id: u16,
    /// ID in `CharaInitParam` for equipment and stats of `c0000` NPCs
    pub chara_init_id: i32,
    /// Collision that loads the enemy
    pub collision_name: String,
    /// Regions for the enemy to patrol
    pub move_point_names: [String; 8],
    pub init_anim_id: i32,
    pub damage_anim_id: i32,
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

impl Default for Enemy {
    fn default() -> Self {
        Self { 
                name: "cXXXX_XXXX".to_string(),
                model_name: Default::default(),
                sib_path: Default::default(),
                position: Default::default(),
                rotation: Default::default(),
                scale: Vector3 { x: 1.0, y: 1.0, z: 1.0 },
                draw_groups: [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF],
                display_groups: [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF],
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
                think_param_id: -1,
                npc_param_id: -1,
                talk_id: -1,
                point_move_type: Default::default(),
                platoon_id: Default::default(),
                chara_init_id: -1,
                collision_name: Default::default(),
                move_point_names: Default::default(),
                init_anim_id: Default::default(),
                damage_anim_id: Default::default(),
            }
    }
}