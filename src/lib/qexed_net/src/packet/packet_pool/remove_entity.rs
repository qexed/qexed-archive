use crate::{
    net_types::{ packet::Packet, var_int::VarInt},
    packet::{decode::PacketReader, encode::PacketWriter},
};

#[derive(Debug, Default, PartialEq, Clone)]
pub struct RemoveEntity {
    pub entity_ids:Vec<VarInt>,
}
impl RemoveEntity {
    pub fn new() -> Self {
        RemoveEntity {
            entity_ids: vec![],
        }
    }
}
impl Packet for RemoveEntity {
    fn id(&self) -> u32 {
        0x46
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.entity_ids);
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.entity_ids = r.deserialize();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
