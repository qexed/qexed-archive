use crate::{
    net_types::{
          packet::Packet,
    },
    packet::{decode::PacketReader, encode::PacketWriter},
};

#[derive(Debug, Default, PartialEq,Clone)]
pub struct ChatCommand {
    pub message: String,
}

impl ChatCommand {
    pub fn new() -> Self {
        ChatCommand {
            message: "".to_owned(),
        }
    }
}
impl Packet for ChatCommand {
    fn id(&self) -> u32 {
        0x06
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.message);
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.message = r.deserialize();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
