use qexed_net::{net_types::subdata::Subdata, packet::{decode::PacketReader, encode::PacketWriter}};

#[qexed_packet_macros::packet(id = 0x07)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct RegistryData {
    pub id:String,
    pub entries:Vec<Entries>,
}
#[derive(Debug, Default, PartialEq,Clone)]
pub struct Entries {
    pub entry_id: String,
    pub data: Option<crab_nbt::Nbt>,
}
impl Subdata for Entries{
    fn new() -> Self {
        Entries {
            entry_id:"".to_owned(),
            data:None,
        }
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.entry_id);
        w.option(self.data.as_ref());

    }

    fn deserialize(&mut self, r: &mut PacketReader) {
        self.entry_id = r.string();
        self.data = r.option();
    }
}
