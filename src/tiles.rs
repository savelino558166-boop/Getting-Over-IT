use bevy::prelude::*;

#[derive(Resource)]
pub struct TileAssets {
    pub slickblock: Handle<Image>,
    pub block: Handle<Image>,
    pub spike: Handle<Image>,
    pub goal: Handle<Image>,
    pub boost: Handle<Image>,
    pub blockspikes: Handle<Image>,
    pub coin: Handle<Image>,
    pub trigger: Handle<Image>,
}

pub fn load_tiles(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(TileAssets {

        //Blocks
        slickblock: asset_server.load("terrain_snow_block_center.png"),
        block: asset_server.load("bricks_grey.png"),

        //Hazards
        spike: asset_server.load("spikes.png"),
        blockspikes: asset_server.load("block_spikes.png"),

        // Trigger
        goal: asset_server.load("sign_exit.png"),
        boost: asset_server.load("spring.png"),
        coin: asset_server.load("gem_yellow.png"),
        trigger: asset_server.load("gem_red.png"),
    });
}