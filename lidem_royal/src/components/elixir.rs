use bevy::prelude::*;

#[derive(Component)]
pub struct ElixirBar {
    pub current: f32,
    pub max: f32,
}

#[derive(Component)]
pub struct ElixirText;

pub fn elixir_regen_system(
    time: Res<Time>,
    mut bar_query: Query<(&mut ElixirBar, &mut Node)>,
    mut text_query: Query<&mut Text, With<ElixirText>>,
) {
    for (mut elixir, mut style) in bar_query.iter_mut() {
        // Regenerate 1 elixir per second
        if elixir.current < elixir.max {
            elixir.current += time.delta_secs();
            elixir.current = elixir.current.min(elixir.max);
        }

        // Update bar width based on current elixir
        let percentage = elixir.current / elixir.max;
        style.width = Val::Px(300.0 * percentage);

        // Update elixir text
        for mut text in text_query.iter_mut() {
            text.0 = format!("{}/{}", elixir.current as i32, elixir.max as i32);
        }
    }
}