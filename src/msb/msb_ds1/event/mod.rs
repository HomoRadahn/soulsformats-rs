pub mod environment;
pub mod generator;
pub mod light;
pub mod mapoffset;
pub mod message;
pub mod navmesh;
pub mod objact;
pub mod pseudomultiplayer;
pub mod sound;
pub mod sfx;
pub mod spawnpoint;
pub mod treasure;
pub mod wind;

pub use crate::msb::msb_ds1::event::{
    environment::Environment,
    generator::Generator,
    light::Light,
    mapoffset::MapOffset,
    message::Message,
    navmesh::Navmesh,
    objact::ObjAct,
    pseudomultiplayer::PseudoMultiplayer,
    sound::Sound,
    sfx::SFX,
    spawnpoint::SpawnPoint,
    treasure::Treasure,
    wind::Wind
};

/// Systems such as intractable objects, enemy spawners, item pickups
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Events {
    /// Fixed point light sources.
    pub lights: Vec<Light>,
    /// Background music and area-based sounds.
    pub sounds: Vec<Sound>,
    /// Particle effects.
    pub sfx: Vec<SFX>,
    /// Wind that affects SFX in the map; should only be one per map, if any.
    pub wind: Vec<Wind>,
    /// Open pickups on the ground or in chests.
    pub treasures: Vec<Treasure>,
    /// Repeated enemy spawners.
    pub generators: Vec<Generator>,
    /// Pre-placed messages.
    pub messages: Vec<Message>,
    /// Controllers for object interactions.
    pub obj_acts: Vec<ObjAct>,
    /// Possibly related to player spawn points
    pub spawn_points: Vec<SpawnPoint>,
    /// Represents the origin of the map; already accounted for in MSB positions.
    pub map_offsets: Vec<MapOffset>,
    /// Interacts with real Navmeshes in a currently unknown way
    pub navmeshes: Vec<Navmesh>,
    pub environments: Vec<Environment>,
    /// Controls the player being summoned to an NPC's world
    pub pseudo_multiplayers: Vec<PseudoMultiplayer>
}
