/// Player spawn point
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub name: String,
    /// A path to a .sib file, presumed to be a kind of editor placeholder
    pub sib_path: String
}

impl Default for Player {
    fn default() -> Self {
        Self { 
            name: "c0000".to_string(),
            sib_path: Default::default()
        }
    }
}