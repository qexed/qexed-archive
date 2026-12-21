# # 创建根目录
# New-Item -ItemType Directory -Path "qexed_entity" -Force

# 进入项目目录
Set-Location "qexed_entity"

# # 创建 Cargo.toml
# New-Item -ItemType File -Path "Cargo.toml" -Force

# 创建 src 目录结构
New-Item -ItemType Directory -Path "src/entity/metadata" -Force
New-Item -ItemType Directory -Path "src/entity/entities/mob" -Force
New-Item -ItemType Directory -Path "src/entity/entities/animal" -Force
New-Item -ItemType Directory -Path "src/entity/entities/water_creature" -Force
New-Item -ItemType Directory -Path "src/entity/entities/vehicle/boat" -Force
New-Item -ItemType Directory -Path "src/entity/entities/vehicle/minecart" -Force
New-Item -ItemType Directory -Path "src/entity/entities/projectile" -Force
New-Item -ItemType Directory -Path "src/entity/entities/ambient" -Force
New-Item -ItemType Directory -Path "src/entity/entities/passive" -Force
New-Item -ItemType Directory -Path "src/entity/entities/player" -Force
New-Item -ItemType Directory -Path "src/entity/entities/other" -Force
New-Item -ItemType Directory -Path "src/ai" -Force
New-Item -ItemType Directory -Path "src/nbt" -Force
New-Item -ItemType Directory -Path "src/resources" -Force
New-Item -ItemType Directory -Path "resources" -Force
New-Item -ItemType Directory -Path "generated" -Force

# 创建所有源文件
New-Item -ItemType File -Path "src/lib.rs" -Force
New-Item -ItemType File -Path "src/error.rs" -Force

# entity 模块文件
New-Item -ItemType File -Path "src/entity/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/types.rs" -Force
New-Item -ItemType File -Path "src/entity/registry.rs" -Force
New-Item -ItemType File -Path "src/entity/data.rs" -Force
New-Item -ItemType File -Path "src/entity/categories.rs" -Force

# entity/metadata 模块文件
New-Item -ItemType File -Path "src/entity/metadata/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/metadata/keys.rs" -Force
New-Item -ItemType File -Path "src/entity/metadata/values.rs" -Force
New-Item -ItemType File -Path "src/entity/metadata/serializer.rs" -Force

# entity/entities 模块文件
New-Item -ItemType File -Path "src/entity/entities/mod.rs" -Force

# 创建所有实体文件（按类别）

# mob 实体
New-Item -ItemType File -Path "src/entity/entities/mob/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/allay.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/armor_stand.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/bat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/bee.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/blaze.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/bogged.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/breeze.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/cave_spider.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/creeper.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/dolphin.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/elder_guardian.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/enderman.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/endermite.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/ender_dragon.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/evoker.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/ghast.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/giant.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/guardian.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/hoglin.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/husk.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/illusioner.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/iron_golem.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/magma_cube.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/phantom.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/piglin.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/piglin_brute.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/pillager.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/polar_bear.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/ravager.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/shulker.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/silverfish.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/skeleton.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/slime.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/spider.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/stray.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/vex.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/vindicator.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/warden.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/witch.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/wither.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/wither_skeleton.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/zoglin.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/zombie.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/zombie_villager.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/mob/zombified_piglin.rs" -Force

# animal 实体
New-Item -ItemType File -Path "src/entity/entities/animal/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/axolotl.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/camel.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/cat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/chicken.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/cow.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/donkey.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/fox.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/frog.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/goat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/happy_ghast.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/horse.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/llama.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/mooshroom.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/mule.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/ocelot.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/panda.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/parrot.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/pig.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/rabbit.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/sheep.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/sniffer.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/squid.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/strider.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/trader_llama.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/turtle.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/wolf.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/skeleton_horse.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/animal/zombie_horse.rs" -Force

# water_creature 实体
New-Item -ItemType File -Path "src/entity/entities/water_creature/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/water_creature/cod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/water_creature/glow_squid.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/water_creature/pufferfish.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/water_creature/salmon.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/water_creature/tadpole.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/water_creature/tropical_fish.rs" -Force

# vehicle 实体
New-Item -ItemType File -Path "src/entity/entities/vehicle/mod.rs" -Force

# boat 实体
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/acacia_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/acacia_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/bamboo_chest_raft.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/bamboo_raft.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/birch_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/birch_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/cherry_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/cherry_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/dark_oak_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/dark_oak_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/jungle_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/jungle_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/mangrove_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/mangrove_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/oak_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/oak_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/pale_oak_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/pale_oak_chest_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/spruce_boat.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/boat/spruce_chest_boat.rs" -Force

# minecart 实体
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/chest_minecart.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/command_block_minecart.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/furnace_minecart.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/hopper_minecart.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/minecart.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/spawner_minecart.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/vehicle/minecart/tnt_minecart.rs" -Force

# projectile 实体
New-Item -ItemType File -Path "src/entity/entities/projectile/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/arrow.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/breeze_wind_charge.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/dragon_fireball.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/egg.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/ender_pearl.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/evoker_fangs.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/experience_bottle.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/fireball.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/firework_rocket.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/fishing_bobber.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/llama_spit.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/shulker_bullet.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/small_fireball.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/snowball.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/spectral_arrow.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/splash_potion.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/lingering_potion.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/trident.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/wind_charge.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/projectile/wither_skull.rs" -Force

# ambient 实体
New-Item -ItemType File -Path "src/entity/entities/ambient/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/ambient/bat.rs" -Force

# passive 实体
New-Item -ItemType File -Path "src/entity/entities/passive/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/passive/villager.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/passive/wandering_trader.rs" -Force

# player 实体
New-Item -ItemType File -Path "src/entity/entities/player/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/player/player.rs" -Force

# other 实体
New-Item -ItemType File -Path "src/entity/entities/other/mod.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/area_effect_cloud.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/block_display.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/end_crystal.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/experience_orb.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/eye_of_ender.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/falling_block.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/glow_item_frame.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/interaction.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/item.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/item_display.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/item_frame.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/leash_knot.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/lightning_bolt.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/marker.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/ominous_item_spawner.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/painting.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/text_display.rs" -Force
New-Item -ItemType File -Path "src/entity/entities/other/tnt.rs" -Force

# ai 模块文件
New-Item -ItemType File -Path "src/ai/mod.rs" -Force
New-Item -ItemType File -Path "src/ai/behavior.rs" -Force
New-Item -ItemType File -Path "src/ai/goals.rs" -Force
New-Item -ItemType File -Path "src/ai/scheduler.rs" -Force
New-Item -ItemType File -Path "src/ai/components.rs" -Force

# nbt 模块文件
New-Item -ItemType File -Path "src/nbt/mod.rs" -Force
New-Item -ItemType File -Path "src/nbt/serializer.rs" -Force
New-Item -ItemType File -Path "src/nbt/deserializer.rs" -Force
New-Item -ItemType File -Path "src/nbt/entity_serializer.rs" -Force

# resources 模块文件
New-Item -ItemType File -Path "src/resources/mod.rs" -Force
New-Item -ItemType File -Path "src/resources/entity_registry.rs" -Force

# 资源文件
New-Item -ItemType File -Path "resources/entities.json" -Force

# 生成的代码文件
New-Item -ItemType File -Path "generated/entity_types.rs" -Force

# Write-Host "项目结构创建完成！"