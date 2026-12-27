use bevy::state::state::States;

#[derive(States, Debug, Default, Clone, Copy, Eq, Hash, PartialEq)]
pub enum AppState {
    #[default]
    Loading,
    Title,
    Select,
    Results,
    LoadError,
}
