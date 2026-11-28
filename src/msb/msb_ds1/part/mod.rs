pub mod collision;
pub mod connectcollision;
pub mod dummyenemy;
pub mod dummyobject;
pub mod enemy;
pub mod mappiece;
pub mod navmesh;
pub mod object;
pub mod player;

pub use crate::msb::msb_ds1::part::{
    collision::Collision,
    connectcollision::ConnectCollision,
    dummyenemy::DummyEnemy,
    dummyobject::DummyObject,
    enemy::Enemy,
    mappiece::MapPiece,
    navmesh::Navmesh,
    object::Object,
    player::Player
};

/// Actual instances of objects in the map
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Parts {
    /// Visual geometry of the map
    pub map_pieces: Vec<MapPiece>,
    /// Dynamic props
    pub objects: Vec<Object>,
    /// Non-player characters
    pub enemies: Vec<Enemy>,
    /// Possibly player spawn points
    pub players: Vec<Player>,
    /// Physical geometry of the map
    pub collisions: Vec<Collision>,
    /// Collision for AI navigation
    pub navmeshes: Vec<Navmesh>,
    /// Objects that don't appear; either unused, or used for cutscenes
    pub dummy_objects: Vec<DummyObject>,
    /// Enemies that don't appear; either unused, or used for cutscenes
    pub dummy_enemies: Vec<DummyEnemy>,
    /// References actual collision that cause it to load another map
    pub connect_collision: Vec<ConnectCollision>
}