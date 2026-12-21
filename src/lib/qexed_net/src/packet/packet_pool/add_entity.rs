use uuid::Uuid;

use crate::{
    net_types::{self, packet::Packet, position::Position, var_int::VarInt},
    packet::{decode::PacketReader, encode::PacketWriter},
};

#[derive(Debug, Default, PartialEq, Clone)]
pub struct AddEntity {
    pub entity_id: i32,
    pub entity_uuid: Uuid,
    pub entity_type: VarInt, // 149:player
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub pitch: u8,
    pub yaw: u8,
    pub head_yaw: u8,
    pub data: u8,
    pub velocity_x: i16,
    pub velocity_y: i16,
    pub velocity_z: i16,
}
impl AddEntity {
    pub fn new() -> Self {
        AddEntity {
            entity_id: 0,
            entity_uuid: Uuid::nil(),
            entity_type: net_types::var_int::VarInt(0),
            x: 0.0,
            y: 0.0,
            z: 0.0,
            pitch: 0,
            yaw: 0,
            head_yaw: 0,
            data: 0,
            velocity_x: 0,
            velocity_y: 0,
            velocity_z: 0,
        }
    }
}
impl Packet for AddEntity {
    fn id(&self) -> u32 {
        0x01
    }
    fn serialize(&self, w: &mut PacketWriter) {
        w.serialize(&self.entity_id);
        w.serialize(&self.entity_uuid);
        w.serialize(&self.entity_type);
        w.serialize(&self.x);
        w.serialize(&self.y);
        w.serialize(&self.z);
        w.serialize(&self.pitch);
        w.serialize(&self.yaw);
        w.serialize(&self.head_yaw);
        w.serialize(&self.data);
        w.serialize(&self.velocity_x);
        w.serialize(&self.velocity_y);
        w.serialize(&self.velocity_z);
    }
    fn deserialize(&mut self, r: &mut PacketReader) {
        self.entity_id = r.deserialize();
        self.entity_uuid = r.deserialize();
        self.entity_type = r.deserialize();
        self.x = r.deserialize();
        self.y = r.deserialize();
        self.z = r.deserialize();
        self.pitch = r.deserialize();
        self.yaw = r.deserialize();
        self.head_yaw = r.deserialize();
        self.data = r.deserialize();
        self.velocity_x = r.deserialize();
        self.velocity_y = r.deserialize();
        self.velocity_z = r.deserialize();
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
