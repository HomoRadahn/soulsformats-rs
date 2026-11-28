/// Non-player character
#[derive(Clone, Debug, PartialEq)]
pub struct Enemy {
    pub name: String,
    /// A path to a .sib file, presumed to be a kind of editor placeholder
    pub sib_path: String
}

impl Default for Enemy {
    fn default() -> Self {
        Self { 
            name: "cXXXX".to_string(),
            sib_path: Default::default()
        }
    }
}