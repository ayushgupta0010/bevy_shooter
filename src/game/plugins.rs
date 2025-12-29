use bevy::{app::PluginGroupBuilder, prelude::*};

use crate::{
    // audio::AudioPlugin, combat::CombatPlugin, network::NetworkPlugin, physics::PhysicsPlugin,
    // player::PlayerPlugin,
    rendering::RenderingPlugin,
};

pub struct GamePlugins;

impl PluginGroup for GamePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(RenderingPlugin)
        // .add(PhysicsPlugin)
        // .add(PlayerPlugin)
        // .add(CombatPlugin)
        // .add(AudioPlugin)
        // .add(NetworkPlugin)
    }
}
