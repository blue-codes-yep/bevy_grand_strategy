use bevy::prelude::*;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;

mod camera;
mod debug;
mod persistence;
mod provinces;
mod simulation;
mod terrain;
mod units;

use camera::CameraPlugin;
use debug::DebugPlugin;
use persistence::PersistencePlugin;
use provinces::ProvincePlugin;
use simulation::SimulationPlugin;
use terrain::TerrainPlugin;
use units::UnitsPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_plugins(TerrainPlugin)
        .add_plugins(ProvincePlugin)
        .add_plugins(SimulationPlugin)
        .add_plugins(CameraPlugin)
        .add_plugins(PersistencePlugin)
        .add_plugins(UnitsPlugin)
        .add_plugins(DebugPlugin)
        .run();
}
