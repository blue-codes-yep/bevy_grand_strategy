// Camera system plugin
use bevy::prelude::*;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_test_camera);
    }
}

/// Temporary test camera setup for terrain visualization
fn setup_test_camera(mut commands: Commands) {
    // Spawn a camera with top-down strategic view (512x512 grid)
    // Positioned high above with slight angle for depth perception
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(256.0, 400.0, 150.0).looking_at(Vec3::new(256.0, 0.0, 256.0), Vec3::Y),
    ));

    // Add a directional light from above for even illumination
    commands.spawn((
        DirectionalLight {
            illuminance: 15000.0,
            shadows_enabled: false, // Disable shadows for cleaner strategic view
            ..default()
        },
        Transform::from_xyz(256.0, 500.0, 256.0).looking_at(Vec3::new(256.0, 0.0, 256.0), Vec3::Y),
    ));
}
