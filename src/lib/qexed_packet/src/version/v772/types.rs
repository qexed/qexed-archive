// use qexed_net::packet::encode::PacketWriter;
// use qexed_net::packet::decode::PacketReader;
// use qexed_net::net_types::subdata::Subdata;
// pub struct Optvarint(qexed_net::net_types::var_int::VarInt);
// pub struct Vec2f {
//     pub x:f32,
//     pub y:f32,
// }
// pub struct Vec3f {
//     pub x:f32,
//     pub y:f32,
//     pub z:f32,
// }
// pub struct Vec4f {
//     pub x:f32,
//     pub y:f32,
//     pub z:f32,
//     pub w:f32,
// }
// pub struct Vec3f64 {
//     pub x:f64,
//     pub y:f64,
//     pub z:f64,
// }
// pub struct Vec3i {
//     pub x:qexed_net::net_types::var_int::VarInt,
//     pub y:qexed_net::net_types::var_int::VarInt,
//     pub z:qexed_net::net_types::var_int::VarInt,
// }
// pub struct Containerid(qexed_net::net_types::var_int::VarInt);
// pub struct Slotcomponenttype {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent1 {
//     pub value:Vec<Anonymousnbt>,
// }
// pub struct _AnonSlotcomponent2 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent5 {
//     pub id:qexed_net::net_types::var_int::VarInt,
//     pub level:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent3 {
//     pub enchantments:Vec<_AnonSlotcomponent5>,
// }
// pub struct _AnonSlotcomponent8 {
//     pub id:qexed_net::net_types::var_int::VarInt,
//     pub level:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent6 {
//     pub enchantments:Vec<_AnonSlotcomponent8>,
// }
// pub struct _AnonSlotcomponent9 {
//     pub predicates:Vec<Itemblockpredicate>,
// }
// pub struct _AnonSlotcomponent11 {
//     pub predicates:Vec<Itemblockpredicate>,
// }
// pub struct _AnonSlotcomponent16 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent17 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent15 {
//     pub type_id:qexed_net::net_types::var_int::VarInt,
//     pub name:String,
//     pub value:f64,
//     pub operation:_AnonSlotcomponent16,
//     pub slot:_AnonSlotcomponent17,
// }
// pub struct _AnonSlotcomponent19 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent18 {
//     pub r#type:_AnonSlotcomponent19,
//     pub component:_AnonSlotcomponent20,
// }
// pub struct _AnonSlotcomponent13 {
//     pub attributes:Vec<_AnonSlotcomponent15>,
//     pub display:_AnonSlotcomponent18,
// }
// pub struct _AnonSlotcomponent21 {
//     pub floats:Vec<f32>,
//     pub flags:Vec<bool>,
//     pub strings:Vec<String>,
//     pub colors:Vec<i32>,
// }
// pub struct _AnonSlotcomponent26 {
//     pub hide_tooltip:bool,
//     pub hidden_components:Vec<qexed_net::net_types::var_int::VarInt>,
// }
// pub struct _AnonSlotcomponent30 {
//     pub horizontal_blocking_angle:f32,
//     pub r#type:Option<Idset>,
//     pub base:f32,
//     pub factor:f32,
// }
// pub struct _AnonSlotcomponent31 {
//     pub threshold:f32,
//     pub base:f32,
//     pub factor:f32,
// }
// pub struct _AnonSlotcomponent28 {
//     pub block_delay_seconds:f32,
//     pub disable_cooldown_scale:f32,
//     pub damage_reductions:Vec<_AnonSlotcomponent30>,
//     pub item_damage:_AnonSlotcomponent31,
//     pub bypassed_by:Option<String>,
//     pub block_sound:Option<Itemsoundholder>,
//     pub disable_sound:Option<Itemsoundholder>,
// }
// pub struct _AnonSlotcomponent32 {
//     pub nutrition:qexed_net::net_types::var_int::VarInt,
//     pub saturation_modifier:f32,
//     pub can_always_eat:bool,
// }
// pub struct _AnonSlotcomponent34 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent33 {
//     pub consume_seconds:f32,
//     pub animation:_AnonSlotcomponent34,
//     pub sound:Itemsoundholder,
//     pub makes_particles:bool,
//     pub effects:Vec<Itemconsumeeffect>,
// }
// pub struct _AnonSlotcomponent36 {
//     pub seconds:f32,
//     pub cooldown_group:Option<String>,
// }
// pub struct _AnonSlotcomponent39 {
//     pub blocks:Idset,
//     pub speed:Option<f32>,
//     pub correct_drop_for_blocks:Option<bool>,
// }
// pub struct _AnonSlotcomponent37 {
//     pub rules:Vec<_AnonSlotcomponent39>,
//     pub default_mining_speed:f32,
//     pub damage_per_block:qexed_net::net_types::var_int::VarInt,
//     pub can_destroy_blocks_in_creative:bool,
// }
// pub struct _AnonSlotcomponent40 {
//     pub item_damage_per_attack:qexed_net::net_types::var_int::VarInt,
//     pub disable_blocking_for_seconds:f32,
// }
// pub struct _AnonSlotcomponent42 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent41 {
//     pub slot:_AnonSlotcomponent42,
//     pub sound:Itemsoundholder,
//     pub model:Option<String>,
//     pub camera_overlay:Option<String>,
//     pub allowed_entities:Option<Idset>,
//     pub dispensable:bool,
//     pub swappable:bool,
//     pub damageable:bool,
//     pub equip_on_interact:bool,
//     pub shearable:bool,
//     pub shearing_sound:Itemsoundholder,
// }
// pub struct _AnonSlotcomponent43 {
//     pub items:Idset,
// }
// pub struct _AnonSlotcomponent44 {
//     pub effects:Vec<Itemconsumeeffect>,
// }
// pub struct _AnonSlotcomponent46 {
//     pub projectiles:Vec<Slot>,
// }
// pub struct _AnonSlotcomponent48 {
//     pub contents:Vec<Slot>,
// }
// pub struct _AnonSlotcomponent50 {
//     pub potion_id:Option<qexed_net::net_types::var_int::VarInt>,
//     pub custom_color:Option<i32>,
//     pub custom_effects:Vec<Itempotioneffect>,
//     pub custom_name:Option<String>,
// }
// pub struct _AnonSlotcomponent54 {
//     pub effect:qexed_net::net_types::var_int::VarInt,
//     pub duration:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent52 {
//     pub effects:Vec<_AnonSlotcomponent54>,
// }
// pub struct _AnonSlotcomponent55 {
//     pub pages:Vec<Itembookpage>,
// }
// pub struct _AnonSlotcomponent57 {
//     pub raw_title:String,
//     pub filtered_title:Option<String>,
//     pub author:String,
//     pub generation:qexed_net::net_types::var_int::VarInt,
//     pub pages:Vec<Itemwrittenbookpage>,
//     pub resolved:bool,
// }
// pub struct _AnonSlotcomponent59 {
//     pub material:_AnonSlotcomponent60,
//     pub pattern:_AnonSlotcomponent61,
// }
// pub struct _AnonSlotcomponent62 {
//     pub has_holder:bool,
//     pub data:_AnonSlotcomponent63,
// }
// pub struct _AnonSlotcomponent65 {
//     pub has_holder:bool,
//     pub material:_AnonSlotcomponent66,
// }
// pub struct _AnonSlotcomponent68 {
//     pub has_holder:bool,
//     pub song:_AnonSlotcomponent69,
// }
// pub struct _AnonSlotcomponent73 {
//     pub dimension:String,
//     pub position:Position,
// }
// pub struct _AnonSlotcomponent72 {
//     pub value:Option<_AnonSlotcomponent73>,
// }
// pub struct _AnonSlotcomponent71 {
//     pub global_position:_AnonSlotcomponent72,
//     pub tracked:bool,
// }
// pub struct _AnonSlotcomponent74 {
//     pub flight_duration:qexed_net::net_types::var_int::VarInt,
//     pub explosions:Vec<Itemfireworkexplosion>,
// }
// pub struct _AnonSlotcomponent78 {
//     pub name:String,
//     pub value:String,
//     pub signature:Option<String>,
// }
// pub struct _AnonSlotcomponent76 {
//     pub name:Option<String>,
//     pub uuid:Option<uuid::Uuid>,
//     pub properties:Vec<_AnonSlotcomponent78>,
// }
// pub struct _AnonSlotcomponent79 {
//     pub layers:Vec<Bannerpatternlayer>,
// }
// pub struct _AnonSlotcomponent81 {
//     pub decorations:Vec<qexed_net::net_types::var_int::VarInt>,
// }
// pub struct _AnonSlotcomponent83 {
//     pub contents:Vec<Slot>,
// }
// pub struct _AnonSlotcomponent87 {
//     pub name:String,
//     pub value:String,
// }
// pub struct _AnonSlotcomponent85 {
//     pub properties:Vec<_AnonSlotcomponent87>,
// }
// pub struct _AnonSlotcomponent90 {
//     pub nbt_data:Anonymousnbt,
//     pub ticks_in_hive:qexed_net::net_types::var_int::VarInt,
//     pub min_ticks_in_hive:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonSlotcomponent88 {
//     pub bees:Vec<_AnonSlotcomponent90>,
// }
// pub struct Slotcomponent {
//     pub r#type:Slotcomponenttype,
//     pub data:_AnonSlotcomponent0,
// }
// pub struct Itemsoundevent {
//     pub sound_name:String,
//     pub fixed_range:Option<f32>,
// }
// pub struct _AnonItemfireworkexplosion0 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct Itemfireworkexplosion {
//     pub shape:_AnonItemfireworkexplosion0,
//     pub colors:Vec<i32>,
//     pub fade_colors:Vec<i32>,
//     pub has_trail:bool,
//     pub has_twinkle:bool,
// }
// pub struct Itemeffectdetail {
//     pub amplifier:qexed_net::net_types::var_int::VarInt,
//     pub duration:qexed_net::net_types::var_int::VarInt,
//     pub ambient:bool,
//     pub show_particles:bool,
//     pub show_icon:bool,
//     pub hidden_effect:Option<Itemeffectdetail>,
// }
// pub struct Itempotioneffect {
//     pub id:qexed_net::net_types::var_int::VarInt,
//     pub details:Itemeffectdetail,
// }
// pub struct _AnonItemblockproperty1 {
//     pub exact_value:String,
// }
// pub struct _AnonItemblockproperty2 {
//     pub min_value:String,
//     pub max_value:String,
// }
// pub struct Itemblockproperty {
//     pub name:String,
//     pub is_exact_match:bool,
//     pub value:_AnonItemblockproperty0,
// }
// pub struct Exactcomponentmatcher {
//     pub value:Vec<Slotcomponent>,
// }
// pub struct Datacomponentmatchers {
//     pub exact_matchers:Exactcomponentmatcher,
//     pub partial_matchers:Vec<qexed_net::net_types::var_int::VarInt>,
// }
// pub struct _AnonItemblockpredicate0 {
//     pub value:Option<_AnonItemblockpredicate1>,
// }
// pub struct _AnonItemblockpredicate3 {
//     pub value:Vec<Itemblockproperty>,
// }
// pub struct _AnonItemblockpredicate2 {
//     pub value:Option<_AnonItemblockpredicate3>,
// }
// pub struct Itemblockpredicate {
//     pub block_set:_AnonItemblockpredicate0,
//     pub properties:_AnonItemblockpredicate2,
//     pub nbt:Anonoptionalnbt,
//     pub components:Datacomponentmatchers,
// }
// pub struct Itembookpage {
//     pub content:String,
//     pub filtered_content:Option<String>,
// }
// pub struct Itemwrittenbookpage {
//     pub content:Anonymousnbt,
//     pub filtered_content:Anonoptionalnbt,
// }
// pub struct _AnonItemconsumeeffect0 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonItemconsumeeffect2 {
//     pub effects:Vec<Itempotioneffect>,
//     pub probability:f32,
// }
// pub struct _AnonItemconsumeeffect4 {
//     pub effects:Idset,
// }
// pub struct _AnonItemconsumeeffect5 {
//     pub diameter:f32,
// }
// pub struct _AnonItemconsumeeffect6 {
//     pub sound:Itemsoundholder,
// }
// pub struct Itemconsumeeffect {
//     pub r#type:_AnonItemconsumeeffect0,
//     pub ___anon_value_0:_AnonItemconsumeeffect1,
// }
// pub struct _AnonArmortrimmaterial1 {
//     pub key:String,
//     pub value:String,
// }
// pub struct Armortrimmaterial {
//     pub asset_base:String,
//     pub override_armor_assets:Vec<_AnonArmortrimmaterial1>,
//     pub description:Anonymousnbt,
// }
// pub struct Armortrimpattern {
//     pub asset_id:String,
//     pub description:Anonymousnbt,
//     pub decal:bool,
// }
// pub struct Instrumentdata {
//     pub sound_event:Itemsoundholder,
//     pub use_duration:f32,
//     pub range:f32,
//     pub description:Anonymousnbt,
// }
// pub struct Jukeboxsongdata {
//     pub sound_event:Itemsoundholder,
//     pub description:Anonymousnbt,
//     pub length_in_seconds:f32,
//     pub comparator_output:qexed_net::net_types::var_int::VarInt,
// }
// pub struct Bannerpattern {
//     pub asset_id:String,
//     pub translation_key:String,
// }
// pub struct Bannerpatternlayer {
//     pub pattern:_AnonBannerpatternlayer0,
//     pub color_id:qexed_net::net_types::var_int::VarInt,
// }
// pub struct Untrustedslotcomponent {
//     pub r#type:Slotcomponenttype,
//     pub data:Vec<u8>,
// }
// pub struct _AnonUntrustedslot4 {
//     pub r#type:Slotcomponenttype,
// }
// pub struct _AnonUntrustedslot1 {
// }
// pub struct Untrustedslot {
//     pub item_count:qexed_net::net_types::var_int::VarInt,
//     pub ___anon_value_0:_AnonUntrustedslot0,
// }
// pub struct _AnonSlot4 {
//     pub r#type:Slotcomponenttype,
// }
// pub struct _AnonSlot1 {
// }
// pub struct Slot {
//     pub item_count:qexed_net::net_types::var_int::VarInt,
//     pub ___anon_value_0:_AnonSlot0,
// }
// pub struct _AnonHashedslot1 {
//     pub r#type:Slotcomponenttype,
//     pub hash:i32,
// }
// pub struct _AnonHashedslot3 {
//     pub r#type:Slotcomponenttype,
// }
// pub struct Hashedslot {
//     pub item_id:qexed_net::net_types::var_int::VarInt,
//     pub item_count:qexed_net::net_types::var_int::VarInt,
//     pub components:Vec<_AnonHashedslot1>,
//     pub remove_components:Vec<_AnonHashedslot3>,
// }
// pub struct _AnonParticle0 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonParticle2 {
//     pub red:f32,
//     pub green:f32,
//     pub blue:f32,
//     pub scale:f32,
// }
// pub struct _AnonParticle3 {
//     pub from_red:f32,
//     pub from_green:f32,
//     pub from_blue:f32,
//     pub scale:f32,
//     pub to_red:f32,
//     pub to_green:f32,
//     pub to_blue:f32,
// }
// pub struct _AnonParticle5 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonParticle7 {
//     pub entity_id:qexed_net::net_types::var_int::VarInt,
//     pub entity_eye_height:f32,
// }
// pub struct _AnonParticle4 {
//     pub position_type:_AnonParticle5,
//     pub position:_AnonParticle6,
//     pub ticks:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonParticle8 {
//     pub target:Vec3f64,
//     pub color:u8,
// }
// pub struct Particle {
//     pub r#type:_AnonParticle0,
//     pub data:_AnonParticle1,
// }
// pub struct Ingredient {
//     pub value:Vec<Slot>,
// }
// pub struct Position {
//     pub _value:[u8; 8],
//     pub x:i32,
//     pub z:i64,
//     pub y:i64,
// }
// pub struct Soundsource {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct Packedchunkpos {
//     pub z:i32,
//     pub x:i32,
// }
// pub struct _AnonPreviousmessages2 {
//     pub value:[u8; 256],
// }
// pub struct _AnonPreviousmessages0 {
//     pub id:qexed_net::net_types::var_int::VarInt,
//     pub signature:_AnonPreviousmessages1,
// }
// pub struct Previousmessages {
//     pub value:Vec<_AnonPreviousmessages0>,
// }
// pub struct _AnonEntitymetadataentry0 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonEntitymetadataentry2 {
//     pub value:Option<Anonymousnbt>,
// }
// pub struct _AnonEntitymetadataentry3 {
//     pub pitch:f32,
//     pub yaw:f32,
//     pub roll:f32,
// }
// pub struct _AnonEntitymetadataentry4 {
//     pub value:Option<Position>,
// }
// pub struct _AnonEntitymetadataentry5 {
//     pub value:Option<uuid::Uuid>,
// }
// pub struct _AnonEntitymetadataentry6 {
//     pub value:Vec<Particle>,
// }
// pub struct _AnonEntitymetadataentry7 {
//     pub villager_type:qexed_net::net_types::var_int::VarInt,
//     pub villager_profession:qexed_net::net_types::var_int::VarInt,
//     pub level:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonEntitymetadataentry9 {
//     pub value:Option<String>,
// }
// pub struct Entitymetadataentry {
//     pub key:u8,
//     pub r#type:_AnonEntitymetadataentry0,
//     pub value:_AnonEntitymetadataentry1,
// }
// pub struct Entitymetadatapaintingvariant {
//     pub width:i32,
//     pub height:i32,
//     pub asset_id:String,
//     pub title:Option<Anonymousnbt>,
//     pub author:Option<Anonymousnbt>,
// }
// pub struct Entitymetadata(Entitymetadataentry);
// pub struct _AnonTags0 {
//     pub tag_name:String,
//     pub entries:Vec<qexed_net::net_types::var_int::VarInt>,
// }
// pub struct Tags {
//     pub value:Vec<_AnonTags0>,
// }
// pub struct _AnonChunkblockentity0 {
//     pub _value:[u8; 1],
//     pub x:u8,
//     pub z:u8,
// }
// pub struct Chunkblockentity {
//     pub ___anon_value_0:_AnonChunkblockentity0,
//     pub y:i16,
//     pub r#type:qexed_net::net_types::var_int::VarInt,
//     pub nbt_data:Anonoptionalnbt,
// }
// pub struct _AnonChatSession2 {
//     pub value:Vec<u8>,
// }
// pub struct _AnonChatSession3 {
//     pub value:Vec<u8>,
// }
// pub struct _AnonChatSession1 {
//     pub expire_time:i64,
//     pub key_bytes:_AnonChatSession2,
//     pub key_signature:_AnonChatSession3,
// }
// pub struct _AnonChatSession0 {
//     pub uuid:uuid::Uuid,
//     pub public_key:_AnonChatSession1,
// }
// pub struct ChatSession {
//     pub value:Option<_AnonChatSession0>,
// }
// pub struct _AnonGameProfile1 {
//     pub name:String,
//     pub value:String,
//     pub signature:Option<String>,
// }
// pub struct GameProfile {
//     pub name:String,
//     pub properties:Vec<_AnonGameProfile1>,
// }
// pub struct _AnonCommandNode0 {
//     pub _value:[u8; 1],
//     pub unused:u8,
//     pub allows_restricted:u8,
//     pub has_custom_suggestions:u8,
//     pub has_redirect_node:u8,
//     pub has_command:u8,
//     pub command_node_type:u8,
// }
// pub struct _AnonCommandNode4 {
//     pub name:String,
// }
// pub struct _AnonCommandNode6 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonCommandNode9 {
//     pub _value:[u8; 1],
//     pub unused:u8,
//     pub max_present:u8,
//     pub min_present:u8,
// }
// pub struct _AnonCommandNode8 {
//     pub flags:_AnonCommandNode9,
//     pub min:_AnonCommandNode10,
//     pub max:_AnonCommandNode11,
// }
// pub struct _AnonCommandNode13 {
//     pub _value:[u8; 1],
//     pub unused:u8,
//     pub max_present:u8,
//     pub min_present:u8,
// }
// pub struct _AnonCommandNode12 {
//     pub flags:_AnonCommandNode13,
//     pub min:_AnonCommandNode14,
//     pub max:_AnonCommandNode15,
// }
// pub struct _AnonCommandNode17 {
//     pub _value:[u8; 1],
//     pub unused:u8,
//     pub max_present:u8,
//     pub min_present:u8,
// }
// pub struct _AnonCommandNode16 {
//     pub flags:_AnonCommandNode17,
//     pub min:_AnonCommandNode18,
//     pub max:_AnonCommandNode19,
// }
// pub struct _AnonCommandNode21 {
//     pub _value:[u8; 1],
//     pub unused:u8,
//     pub max_present:u8,
//     pub min_present:u8,
// }
// pub struct _AnonCommandNode20 {
//     pub flags:_AnonCommandNode21,
//     pub min:_AnonCommandNode22,
//     pub max:_AnonCommandNode23,
// }
// pub struct _AnonCommandNode24 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonCommandNode25 {
//     pub _value:[u8; 1],
//     pub unused:u8,
//     pub only_allow_players:u8,
//     pub only_allow_entities:u8,
// }
// pub struct _AnonCommandNode26 {
//     pub _value:[u8; 1],
//     pub unused:u8,
//     pub allow_multiple:u8,
// }
// pub struct _AnonCommandNode27 {
//     pub min:i32,
// }
// pub struct _AnonCommandNode28 {
//     pub registry:String,
// }
// pub struct _AnonCommandNode29 {
//     pub registry:String,
// }
// pub struct _AnonCommandNode30 {
//     pub registry:String,
// }
// pub struct _AnonCommandNode31 {
//     pub registry:String,
// }
// pub struct _AnonCommandNode32 {
//     pub registry:String,
// }
// pub struct _AnonCommandNode5 {
//     pub name:String,
//     pub parser:_AnonCommandNode6,
//     pub properties:_AnonCommandNode7,
//     pub suggestion_type:_AnonCommandNode33,
// }
// pub struct CommandNode {
//     pub flags:_AnonCommandNode0,
//     pub children:Vec<qexed_net::net_types::var_int::VarInt>,
//     pub redirect_node:_AnonCommandNode2,
//     pub extra_node_data:_AnonCommandNode3,
// }
// pub struct _AnonPacketCommonSettings0 {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct PacketCommonSettings {
//     pub locale:String,
//     pub view_distance:i8,
//     pub chat_flags:qexed_net::net_types::var_int::VarInt,
//     pub chat_colors:bool,
//     pub skin_parts:u8,
//     pub main_hand:qexed_net::net_types::var_int::VarInt,
//     pub enable_text_filtering:bool,
//     pub enable_server_listing:bool,
//     pub particle_status:_AnonPacketCommonSettings0,
// }
// pub struct PacketCommonCookieRequest {
//     pub cookie:String,
// }
// pub struct PacketCommonStoreCookie {
//     pub key:String,
//     pub value:Vec<u8>,
// }
// pub struct PacketCommonTransfer {
//     pub host:String,
//     pub port:qexed_net::net_types::var_int::VarInt,
// }
// pub struct PacketCommonCookieResponse {
//     pub key:String,
//     pub value:Vec<u8>,
// }
// pub struct _AnonPacketCommonSelectKnownPacks1 {
//     pub namespace:String,
//     pub id:String,
//     pub version:String,
// }
// pub struct PacketCommonSelectKnownPacks {
//     pub packs:Vec<_AnonPacketCommonSelectKnownPacks1>,
// }
// pub struct _AnonPacketCommonCustomReportDetails1 {
//     pub key:String,
//     pub value:String,
// }
// pub struct PacketCommonCustomReportDetails {
//     pub details:Vec<_AnonPacketCommonCustomReportDetails1>,
// }
// pub struct PacketCommonRemoveResourcePack {
//     pub uuid:Option<uuid::Uuid>,
// }
// pub struct PacketCommonAddResourcePack {
//     pub uuid:uuid::Uuid,
//     pub url:String,
//     pub hash:String,
//     pub forced:bool,
//     pub prompt_message:Option<Anonymousnbt>,
// }
// pub struct Serverlinktype {
//     pub value:qexed_net::net_types::var_int::VarInt,
// }
// pub struct _AnonPacketCommonServerLinks1 {
//     pub has_known_type:bool,
//     pub known_type:_AnonPacketCommonServerLinks2,
//     pub unknown_type:_AnonPacketCommonServerLinks3,
//     pub link:String,
// }
// pub struct PacketCommonServerLinks {
//     pub links:Vec<_AnonPacketCommonServerLinks1>,
// }
// pub struct PacketCommonClearDialog {
// }
// pub struct PacketCommonCustomClickAction {
//     pub id:String,
//     pub nbt:Option<Anonymousnbt>,
// }


#[qexed_packet_macros::substruct]
#[derive(Debug, Default, PartialEq, Clone)]
pub struct KnownPacks {
    pub namespace:String,
    pub id:String,
    pub version:String,
}
