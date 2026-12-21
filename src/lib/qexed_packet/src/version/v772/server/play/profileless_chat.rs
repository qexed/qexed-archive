#[qexed_packet_macros::packet(id = 0x1d)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct ProfilelessChat {
}
impl ProfilelessChat {
    pub fn new() -> Self {
        ProfilelessChat {
        }
    }
}
