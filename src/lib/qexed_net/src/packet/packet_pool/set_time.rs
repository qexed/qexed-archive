use crate::{
    net_types::packet::Packet,
    packet::{decode::PacketReader, encode::PacketWriter},
};

#[derive(Debug, Default, PartialEq, Clone)]
pub struct SetTime {
    pub world_age: i64,
    pub time_of_day: i64,
    pub time_of_day_increasing: bool,
}
impl SetTime {
    pub fn new() -> Self {
        SetTime {
            world_age: 0,
            time_of_day: 0,
            time_of_day_increasing: false,
        }
    }
}
impl Packet for SetTime {
    fn id(&self) -> u32 {
        0x6A
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.world_age);
        w.serialize(&self.time_of_day);
        w.serialize(&self.time_of_day_increasing);
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.world_age = r.deserialize();
        self.time_of_day = r.deserialize();
        self.time_of_day_increasing = r.deserialize();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
