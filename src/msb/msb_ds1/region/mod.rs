pub mod region;

pub use crate::msb::msb_ds1::region::region::{Region};

/// Points and volumes used by scripts and events
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Regions {
    /// All regions in this map
    pub regions: Vec<Region>
}