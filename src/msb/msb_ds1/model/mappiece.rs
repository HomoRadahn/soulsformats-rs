/// Static piece of visual map geometry
#[derive(Clone, Debug, PartialEq)]
pub struct MapPiece {
    pub name: String,
    /// A path to a .sib file, presumed to be a kind of editor placeholder
    pub sib_path: String
}

impl Default for MapPiece {
    fn default() -> Self {
        Self { 
            name: "mXXXXBX".to_string(),
            sib_path: Default::default()
        }
    }
}