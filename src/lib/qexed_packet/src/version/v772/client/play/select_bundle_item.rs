#[qexed_packet_macros::packet(id = 0x02)]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct SelectBundleItem {
//     // pub slot_id:qexed_net::net_types::var_int::VarInt,
//     // pub selected_item_index:qexed_net::net_types::var_int::VarInt,
}
impl SelectBundleItem {
    pub fn new() -> Self {
        SelectBundleItem {
//             // slot_id:qexed_net::net_types::var_int::VarInt(0),
//             // selected_item_index:qexed_net::net_types::var_int::VarInt(0),
        }
    }
}
