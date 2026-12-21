use std::vec;


use crate::{
    net_types::{
        self, bitset::Bitset,  packet::Packet, subdata::Subdata, var_int::VarInt
    },
    packet::{decode::PacketReader, encode::PacketWriter},
};

#[derive(Debug, Default, PartialEq,Clone)]
pub struct ChatMessageCtS {
    pub message: String,
    pub timestamp: u64,
    pub salt: u64,
    pub signature: Option<Vec<u8>>,
    pub message_count: VarInt,
    pub acknowledged: [u8; 3], // 20bit
    pub checksum: u8,
}

impl ChatMessageCtS {
    pub fn new() -> Self {
        ChatMessageCtS {
            message: "".to_owned(),
            timestamp: 0,
            salt: 0,
            signature: None,
            message_count: net_types::var_int::VarInt(0),
            acknowledged: [0u8; 3],
            checksum: 0,
        }
    }
}
impl Packet for ChatMessageCtS {
    fn id(&self) -> u32 {
        0x08
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.message);
        w.serialize(&self.timestamp);
        w.serialize(&self.salt);
        w.option(self.signature.as_ref());
        w.serialize(&self.message_count);
        w.serialize(&self.acknowledged);
        w.serialize(&self.checksum);
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.message = r.deserialize();
        self.timestamp = r.deserialize();
        self.salt = r.deserialize();
        self.signature = r.option();
        self.message_count = r.deserialize();
        self.acknowledged = r.deserialize();
        self.checksum = r.deserialize();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
#[derive(Debug, Default, PartialEq,Clone)]
pub struct Chat{
    pub translation_key:String,
    pub parameters:Vec<VarInt>,
    pub style:crab_nbt::Nbt,
}
impl Subdata for Chat {
    fn new() -> Self {
        Chat { translation_key: "".to_owned(), parameters: vec![], style: crab_nbt::nbt!("root", {}) }
    }

    fn serialize(&self, w: &mut PacketWriter) {
        
        // w.serialize();
    }

    fn deserialize(&mut self, r: &mut PacketReader) {
        todo!()
    }
}
#[derive(Debug, Default, PartialEq,Clone)]
pub struct PlayerChatStC {
    // Header
    pub global_index:VarInt,
    pub sender:uuid::Uuid,
    pub index:VarInt,
    pub message_signature_bytes:Option<[u8; 256]>,
    // Body
    pub message: String,
    pub timestamp: u64,
    pub salt: u64,
    // 未知字段,也未命名
    pub unknown:Vec<UnknownPlayerChat>,
    // Other
    pub unsigned_content:Option<crab_nbt::Nbt>, // 文本组件,json
    pub filter_type:u8,// 这个值我们写0
    pub filter_type_bits:Option<Bitset>,
    // Chat Formatting
    pub chat_type:Chat,// 长度已知，类型未知需要处理
    pub sender_name:crab_nbt::Nbt,// 文本组件
    pub target_name:Option<crab_nbt::Nbt>//文本组件
}
impl PlayerChatStC {
    pub fn new() -> Self {
        PlayerChatStC {
            global_index:net_types::var_int::VarInt(0),
            sender:uuid::Uuid::nil(),
            index:net_types::var_int::VarInt(0),
            message_signature_bytes:None,
            message:"".to_owned(),
            timestamp:0,
            salt:0,
            unknown:vec![],
            unsigned_content:None,
            filter_type:0,
            filter_type_bits:None,
            chat_type:Chat::new(),
            sender_name:crab_nbt::nbt!("root nbt_inner name", {"text": "",}),
            target_name:None,
        }
    }
    
}

impl Packet for PlayerChatStC {
    fn id(&self) -> u32 {
        0x3A
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.global_index);
        w.serialize(&self.sender);
        w.serialize(&self.index);
        w.option(self.message_signature_bytes.as_ref());
        w.serialize(&self.message);
        w.serialize(&self.timestamp);
        w.serialize(&self.salt);
        w.serialize(&self.unknown);
        w.option(self.unsigned_content.as_ref());
        w.serialize(&self.filter_type);
        w.option(self.filter_type_bits.as_ref());
        w.serialize(&self.chat_type);
        w.serialize(&self.sender_name);
        w.option(self.target_name.as_ref());
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.global_index=r.deserialize();
        self.sender=r.deserialize();
        self.index=r.deserialize();
        self.message_signature_bytes=r.option();
        self.message=r.deserialize();
        self.timestamp=r.deserialize();
        self.salt=r.deserialize();
        self.unknown=r.deserialize();
        self.unsigned_content=r.option();
        self.filter_type=r.deserialize();
        self.filter_type_bits=r.option();
        self.chat_type=r.deserialize();
        self.sender_name=r.deserialize();
        self.target_name=r.option();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

#[derive(Debug, Default, PartialEq,Clone)]
pub struct UnknownPlayerChat{
    pub message_id:VarInt,
    pub signature: Option<[u8; 256]>,
}
impl Subdata for UnknownPlayerChat {
    fn new() -> Self {
        UnknownPlayerChat {
            message_id:net_types::var_int::VarInt(0),
            signature:None,
        }
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.message_id);
        w.option(self.signature.as_ref());
    }

    fn deserialize(&mut self, r: &mut PacketReader) {
        self.message_id = r.deserialize();
        self.signature = r.option();
    }
}
