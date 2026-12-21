use qexed_net::{net_types::{subdata::Subdata, var_int::VarInt}, packet::{decode::PacketReader, encode::PacketWriter}};

#[qexed_packet_macros::packet(id = 0x0d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct Tags {
    pub tags:Vec<Tags2>,
}
impl Tags {
    pub fn new() -> Self {
        Tags {
            tags:vec![],
        }
    }
}
#[derive(Debug, Default, PartialEq,Clone)]
pub struct Tags2 {
    pub registry: String,
    pub tags: Vec<Tag>,
}
impl qexed_net::net_types::subdata::Subdata for Tags2{
    fn new() -> Self {
        Tags2 {
            registry:"".to_owned(),
            tags:vec![],
        }
    }
    fn serialize(&self, w: &mut qexed_net::packet::encode::PacketWriter) {
        w.serialize(&self.registry);
        w.serialize(&self.tags);

    }

    fn deserialize(&mut self, r: &mut qexed_net::packet::decode::PacketReader) {
        self.registry = r.string();
        self.tags = r.vec();
    }
}
#[derive(Debug, Default, PartialEq,Clone)]
pub struct Tag {
    pub name: String,
    pub entries: Vec<VarInt>,
}
impl Subdata for Tag{
    fn new() -> Self {
        Tag {
            name:"".to_owned(),
            entries:vec![],
        }
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.name);
        w.serialize(&self.entries);

    }

    fn deserialize(&mut self, r: &mut PacketReader) {
        self.name = r.string();
        self.entries = r.vec();
    }
}
