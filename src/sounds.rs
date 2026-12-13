use bevy::prelude::*;

#[derive(Resource)]
pub struct SoundAssets {
    pub jump: Handle<AudioSource>,
    pub coin: Handle<AudioSource>,
    pub die: Handle<AudioSource>,
    pub dash: Handle<AudioSource>,
    pub goal: Handle<AudioSource>,
    pub glide: Handle<AudioSource>,
}

pub fn load_sounds(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(SoundAssets {
        jump: asset_server.load("mixkit-small-hit-in-a-game-2072.wav"),
        coin: asset_server.load("mixkit-retro-arcade-casino-notification-211.wav"),
        die: asset_server.load("mixkit-arcade-mechanical-bling-210.wav"),
        dash: asset_server.load("mixkit-magic-sweep-game-trophy-257.wav"),
        goal: asset_server.load("mixkit-extra-bonus-in-a-video-game-2045.wav"),
        glide: asset_server.load("mixkit-sci-fi-positive-notification-266.wav"),
    });

}

/// Plays a sound once; the entity removes itself when the sound ends.
pub fn play(commands: &mut Commands, sound: &Handle<AudioSource>) {
    commands.spawn((
        AudioPlayer::new(sound.clone()),
        PlaybackSettings::DESPAWN,
    ));
}