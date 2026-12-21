#[qexed_packet_macros::packet(id = 0x00)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct BundleDelimiter {
}
impl BundleDelimiter {
    pub fn new() -> Self {
        BundleDelimiter {
        }
    }
}
