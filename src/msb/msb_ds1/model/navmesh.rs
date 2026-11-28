/// AI navigation mesh
#[derive(Clone, Debug, PartialEq)]
pub struct Navmesh {
    pub name: String,
    /// A path to a .sib file, presumed to be a kind of editor placeholder
    pub sib_path: String
}

impl Default for Navmesh {
    fn default() -> Self {
        Self {
            name: "nXXXXBX".to_string(),
            sib_path: Default::default()
        }
    }
}