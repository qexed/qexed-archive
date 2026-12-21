#[qexed_packet_macros::packet(id = 0x81)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct CustomReportDetails {
}
impl CustomReportDetails {
    pub fn new() -> Self {
        CustomReportDetails {
        }
    }
}
