
use std::option;

use crate::{
    net_types::{
          packet::Packet, subdata::Subdata, var_int::VarInt
    },
    packet::{decode::PacketReader, encode::PacketWriter},
};

#[derive(Debug, Default, PartialEq,Clone)]
pub struct Commands {
    pub nodes: Vec<Node>,
    pub root_index:VarInt,
}

impl Commands {
    pub fn new() -> Self {
        Commands {
            nodes: vec![],
            root_index:crate::net_types::var_int::VarInt(0),
        }
    }
}
impl Packet for Commands {
    fn id(&self) -> u32 {
        0x10
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.nodes);
        w.serialize(&self.root_index);
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.nodes = r.deserialize();
        self.root_index = r.deserialize();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
#[derive(Debug, Default, PartialEq,Clone)]
pub struct Node {
    pub flags:u8,
    pub children_count:VarInt,
    pub children:Vec<VarInt>,
    pub redirect_node:Option<VarInt>,
    pub name:Option<String>,
    pub parser_id:Option<VarInt>,
    pub properties:Option<u8>,// 实际不是u8!!!这里临时使用u8代替,协议肯定不对,要改这里
    pub suggestions_type:Option<String>

}
impl Subdata for Node {
    fn new() -> Self {
        Node {
            flags: todo!(),
            children_count: todo!(),
            children: todo!(),
            redirect_node: todo!(),
            name: todo!(),
            parser_id: todo!(),
            properties: todo!(),
            suggestions_type: todo!(),
        }
    }
    fn serialize(&self, w: &mut PacketWriter) {
    }

    fn deserialize(&mut self, r: &mut PacketReader) {
    }
}
