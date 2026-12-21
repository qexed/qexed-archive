use qexed_net::net_types::var_int::VarInt;
#[qexed_packet_macros::packet(id = 0x02)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct LoginPluginResponse {
    pub message_id:VarInt,
    pub success:bool,
    pub data:Option<Vec<u8>>,
}
impl LoginPluginResponse {
    pub fn new() -> Self {
        LoginPluginResponse {
            message_id:VarInt(0),
            success:false,
            data:None,
        }
    }
}

// pub struct a {
//     pub b:VarInt,
//     pub c:C,
// }
// pub struct C{
//     _1:i8,
//     _2:(u8),
// }
// impl C{
//     fn serialize(&self, w: &mut PacketWriter,v:VarInt) {
//         // 根据v的值实现
//     }
//     fn deserialize(&mut self, r: &mut PacketReader,v:VarInt) {
//         // 根据v的值实现
//     }
// }
// impl Subdata for a{
//     fn new() -> Self {
//         // 这里不是我们的问题,不显示代码
//     }
//     fn serialize(&self, w: &mut PacketWriter) {
//         self.b.serialize(w);
//         self.c.serialize(w,self.b);
//     }

//     fn deserialize(&mut self, r: &mut PacketReader) {
//         self.b.deserialize(r);
//         self.c.deserialize(r,self.b);
//         // c的实现
//     }
// }