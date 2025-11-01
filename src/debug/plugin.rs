// Debug system plugin
use bevy::prelude::*;
use crate::debug::ui::{debug_ui_system, debug_input_system, DebugSettings};

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<DebugSettings>()
            .add_systems(Update, (debug_input_system, debug_ui_system).chain());
    }
}
