/// Dynamic prop
#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub name: String,
    /// A path to a .sib file, presumed to be a kind of editor placeholder
    pub sib_path: String
}

impl Default for Object {
    fn default() -> Self {
        Self { 
            name: "oXXXX".to_string(),
            sib_path: Default::default()
        }
    }
}