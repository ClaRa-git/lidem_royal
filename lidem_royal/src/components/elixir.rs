use bevy::prelude::*;

#[derive(Component)]
pub struct ElixirBar {
    pub current: f32,
    pub max: f32,
}

pub fn elixir_regen_system(
    time: Res<Time>,
    mut query: Query<(&mut ElixirBar, &mut Node)>,
) {
    for (mut elixir, mut style) in query.iter_mut() {
        // Regenerate 1 elixir per second
        if elixir.current < elixir.max {
            elixir.current += time.delta_secs();
            elixir.current = elixir.current.min(elixir.max);
        }

        // Update bar width based on current elixir
        let percentage = elixir.current / elixir.max;
        style.width = Val::Px(300.0 * percentage);
    }
}