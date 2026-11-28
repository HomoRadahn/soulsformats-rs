/// Static piece of physical map geometry
#[derive(Clone, Debug, PartialEq)]
pub struct Collision {
    pub name: String,
    /// A path to a .sib file, presumed to be a kind of editor placeholder
    pub sib_path: String
}

impl Default for Collision {
    fn default() -> Self {
        Self { 
            name: "hXXXXBX".to_string(),
            sib_path: Default::default()
        }
    }
}