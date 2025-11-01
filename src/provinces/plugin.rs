// Province system plugin
use bevy::prelude::*;
use super::generation::*;

pub struct ProvincePlugin;

impl Plugin for ProvincePlugin {
    fn build(&self, app: &mut App) {
        // Initialize resources
        app.init_resource::<ProvinceConfig>()
            .init_resource::<SelectedProvince>();
        
        // Add province generation systems
        // These run after terrain generation
        app.add_systems(
            Startup,
            (
                generate_provinces,
                create_province_boundaries,
            ).chain().after(crate::terrain::generation::generate_voxel_grid),
        );
        
        // Add province interaction systems
        app.add_systems(
            Update,
            (
                handle_province_selection,
                display_selected_province_info,
            ),
        );
    }
}
