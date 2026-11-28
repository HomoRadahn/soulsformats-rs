use crate::{ByteIO, DcxIO, FileIO};
use crate::io::{Endian, StreamIO, BinaryReader, BinaryWriter};

use crate::msb::msb_ds1::{
    model::Models,
    event::Events,
    part::Parts,
    region::Regions
};

use std::io::{self, Read, Write, Seek};

pub mod event;
pub mod model;
pub mod part;
pub mod region;

/// Map layout file used in DS1 and DSR.
pub struct MsbDS1 {
    /// Endianness of the data.
    pub endian: Endian,
    /// Model files available for [`Parts`] to use.
    pub models: Models,
    /// Systems such as intractable objects, enemy spawners, item pickups.
    pub events: Events,
    /// Points and areas of space.
    pub regions: Regions,
    /// Actual instances of objects in the map.
    pub parts: Parts,
}

impl StreamIO<MsbDS1> for MsbDS1 {
    fn read<R>(br: &mut BinaryReader<R>) -> io::Result<MsbDS1>
    where
        R: Read + Seek {
        todo!()
    }

    fn write<W>(&self, bw: &mut BinaryWriter<W>) -> io::Result<()>
    where
        W: Write + Seek {
        todo!()
    }
}

impl ByteIO<MsbDS1> for MsbDS1 {}
impl FileIO<MsbDS1> for MsbDS1 {}
impl DcxIO<MsbDS1> for MsbDS1 {}