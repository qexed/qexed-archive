#[qexed_packet_macros::packet(id = 0x14)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct CookieResponse {
}
impl CookieResponse {
    pub fn new() -> Self {
        CookieResponse {
        }
    }
}
