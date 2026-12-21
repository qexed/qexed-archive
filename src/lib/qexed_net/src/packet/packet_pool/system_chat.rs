use crab_nbt::Nbt;

use crate::{
    net_types::packet::Packet,
    packet::{decode::PacketReader, encode::PacketWriter},
};

/// 空数据包,处理报错的
#[derive(Debug, Default, PartialEq,Clone)]
pub struct SystemChat {
    pub content: Nbt,  // 文本组件
    pub overlay: bool, // 是否显示在动作栏而非聊天框
}

impl SystemChat {
    pub fn new() -> Self {
        SystemChat {
            content: crab_nbt::nbt!("root nbt_inner name", {
                "text": "114514",
            }),
            overlay: false,
        }
    }
}

impl Packet for SystemChat {
    fn id(&self) -> u32 {
        0x72
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.content);
        w.serialize(&self.overlay);
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.content = r.deserialize();
        self.overlay = r.deserialize();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
