#[qexed_packet_macros::packet(id = 0x01)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct EncryptionResponse {
    pub shared_secret: Vec<u8>,
    pub verify_token: Vec<u8>,
}
impl EncryptionResponse {
    pub fn new() -> Self {
        EncryptionResponse {
            shared_secret: vec![],
            verify_token: vec![],
        }
    }
}