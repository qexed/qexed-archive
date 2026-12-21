use uuid::Uuid;

use crate::{
    net_types::packet::Packet,
    packet::{decode::PacketReader, encode::PacketWriter, packet_pool::BcIpForward},
};
// Qexed内部数据包宏,方便生成
macro_rules! QexedPacket {
    ($name:ident, $id:expr) => {
        #[derive(Debug, Default, PartialEq,Clone)]
        pub struct $name {}

        impl $name {
            pub fn new() -> Self {
                $name {}
            }
        }

        impl Packet for $name {
            fn id(&self) -> u32 {
                $id // 直接使用传入的 ID
            }
            fn serialize(&self, _w: &mut PacketWriter) {}
            fn deserialize(&mut self, _r: &mut PacketReader) {}
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
    };
    ($name:ident { $($field:vis $field_name:ident : $field_type:ty),* $(,)? }, $id:expr) => {
        #[derive(Debug, Default, PartialEq,Clone)]
        pub struct $name {
            $($field $field_name: $field_type),*
        }

        impl $name {
            pub fn new($($field_name: $field_type),*) -> Self {
                $name {
                    $($field_name),*
                }
            }
        }
        impl Packet for $name {
            fn id(&self) -> u32 {$id}
            fn serialize(&self, _w: &mut PacketWriter) {}
            fn deserialize(&mut self, _r: &mut PacketReader) {}
            fn as_any(&self) -> &dyn std::any::Any {self}
        }
    };
}
QexedPacket!(QexedPingStatus, 4096);
QexedPacket!(QexedBcIpForward{
    pub bc_ip_forward:BcIpForward
}, 4097);
QexedPacket!(QexedPlayerJoin{
    pub player:Uuid,
    pub entity_id: i32,
    pub locale:String,
    pub view_distance: i8,
    pub chunks_pos: Vec<(i32, i32)>,
},4098);
QexedPacket!(QexedPlayerExit{
    pub player:Uuid,
},4099);

QexedPacket!(QexedAliveIdUpdate{
    pub alive_id:u64,
},4100);

QexedPacket!(QexedGlobalSystemMessage{
    pub system_chat:super::SystemChat,
},4101);

QexedPacket!(QexedGloablTimeUpdate{
    pub set_time:super::SetTime,
},4102);