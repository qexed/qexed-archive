use crate::{
    net_types::packet::Packet,
    packet::{decode::PacketReader, encode::PacketWriter},
};

/// 空数据包,处理报错的
#[derive(Debug, Default, PartialEq,Clone)]
pub struct BcIpForward {
    pub original_host: String,       // 原始连接地址（如 "127.0.0.1"）
    pub client_ip: String,            // 真实客户端 IP
    pub client_uuid: String,         // 客户端 UUID（如 "f1e6dddb44504ab49b4f9cc9bbb757c8"）
    pub textures: String,  // 皮肤纹理数据（不解析,丢给qexed_core处理
}
impl BcIpForward {
    pub fn new() -> Self {
        BcIpForward {
            original_host:"127.0.0.1".to_owned(),
            client_ip:"127.0.0.1".to_owned(),
            client_uuid:"".to_owned(),
            textures:"".to_owned(),
        }
    }
    pub fn decode(server_address:String)->Option<Self>{
        // 按空字符分割字段
        let parts: Vec<&str> = server_address.split('\0').collect();
        if parts.len() < 3 {
            return None;
        }

        // 提取基础字段
        let original_host = parts[0].to_string();
        let client_ip = parts[1].to_string();
        let client_uuid = parts[2].to_string();
        let mut textures = "".to_string();
        if parts.len() > 3 {
            // 解析 JSON 格式的皮肤数据
            textures = parts[3].to_string();
        }
        Some(Self {
            original_host,
            client_ip,
            client_uuid,
            textures,
        })
    }
}
