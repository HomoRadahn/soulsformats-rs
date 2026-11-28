use crate::io::Vector3;

#[derive(Debug, Clone, PartialEq, Default)]
pub enum Shape {
    #[default]
    Point,
    Circle { radius: f32 },
    Sphere { radius: f32 },
    Cylinder { radius: f32, height: f32 },
    Rectangle { width: f32, depth: f32 },
    Box { width: f32, depth: f32, height: f32 }
}

/// Point or volume used by scripts or events
#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub name: String,
    /// Physical shape of the region
    pub shape: Shape,
    /// Location
    pub position: Vector3,
    /// Rotation in degrees
    pub rotation: Vector3,
    /// Identifier in external files
    pub entity_id: i32
}

impl Default for Region {
    fn default() -> Self {
        Self { 
            name: "Region".to_string(),
            shape: Default::default(),
            position: Default::default(),
            rotation: Default::default(),
            entity_id: -1
        }
    }
}