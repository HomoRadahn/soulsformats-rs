pub mod collision;
pub mod enemy;
pub mod navmesh;
pub mod mappiece;
pub mod object;
pub mod player;

pub use crate::msb::msb_ds1::model::{
    collision::Collision,
    enemy::Enemy,
    navmesh::Navmesh,
    mappiece::MapPiece,
    object::Object,
    player::Player
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Models {
    /// Fixed terrain and scenery
    pub map_pieces: Vec<MapPiece>,
    /// Dynamic props
    pub objects: Vec<Object>,
    /// Non-player entities
    pub enemies: Vec<Enemy>,
    /// Possibly player spawn points
    pub players: Vec<Player>,
    /// Physics collision
    pub collisions: Vec<Collision>,
    /// Collision for AI navigation
    pub navmeshes: Vec<Navmesh>
}