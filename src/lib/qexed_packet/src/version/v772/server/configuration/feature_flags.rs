#[qexed_packet_macros::packet(id = 0x0c)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct FeatureFlags {
    pub features:Vec<String>,
}
impl FeatureFlags {
    pub fn new() -> Self {
        FeatureFlags {
            features:vec![],
        }
    }
}
