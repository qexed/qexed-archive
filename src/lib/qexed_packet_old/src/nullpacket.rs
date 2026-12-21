/// 空数据包,处理报错的
#[derive(Debug, Default, PartialEq,Clone)]
pub struct NullPacket {}
impl NullPacket {
    pub fn new() -> Self {
        NullPacket {}
    }
}
impl qexed_net::net_types::packet::Packet for NullPacket {
    fn id(&self) -> u32 {
        0xfff
    }
    fn serialize(&self, _w: &mut qexed_net::packet::encode::PacketWriter) {}
    fn deserialize(&mut self, _r: &mut qexed_net::packet::decode::PacketReader) {}
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
