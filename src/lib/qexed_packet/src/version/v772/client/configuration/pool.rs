use crate::nullpacket::NullPacket;
use crate::version::v772::client::configuration::settings::Settings;
use crate::version::v772::client::configuration::cookie_response::CookieResponse;
use crate::version::v772::client::configuration::custom_payload::CustomPayload;
use crate::version::v772::client::configuration::finish_configuration::FinishConfiguration;
use crate::version::v772::client::configuration::keep_alive::KeepAlive;
use crate::version::v772::client::configuration::pong::Pong;
use crate::version::v772::client::configuration::resource_pack_receive::ResourcePackReceive;
use crate::version::v772::client::configuration::select_known_packs::SelectKnownPacks;
use crate::version::v772::client::configuration::custom_click_action::CustomClickAction;
use qexed_net::net_types::subdata::Subdata;
qexed_packet_macros::id_to_packet!([
    Settings,
    CookieResponse,
    CustomPayload,
    FinishConfiguration,
    KeepAlive,
    Pong,
    ResourcePackReceive,
    SelectKnownPacks,
    CustomClickAction,
 ], NullPacket);
