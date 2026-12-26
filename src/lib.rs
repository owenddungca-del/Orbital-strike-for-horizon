//! Orbital Strike Cannon.
//! Sneak and break a redstone block for a Nuke Shot, or a lapis block for a Stab Shot.
//! The strike lands where the block was.

mod cannon;

use mod_api::{self, BreakBlockEvent, EntitySpawn, Flow, Hooks, ServerHost};

#[derive(Default)]
struct OrbitalCannon;

#[mod_api::horizon_mod]
impl Hooks for OrbitalCannon {
    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        if player.is_secondary_use_active(host) != Some(true) {
            return Flow::Continue;
        }
        let Some(level) = player.level(host) else {
            return Flow::Continue;
        };
        let Some(block) = level.block(host, event.pos) else {
            return Flow::Continue;
        };

        // Centre of the broken block.
        let [x, y, z] = event.pos.map(|v| f64::from(v) + 0.5);
        let shots = match &*block.id(host) {
            "minecraft:redstone_block" => cannon::nuke([x, y, z]),
            "minecraft:lapis_block" => cannon::stab([x, y, z], -64.0),
            _ => return Flow::Continue,
        };

        for shot in shots {
            // TNT keeps its normal 4 second fuse.
            let _ = level.spawn_entity(host, "minecraft:tnt", shot.pos, &EntitySpawn::default());
        }
        Flow::Continue
    }
}
