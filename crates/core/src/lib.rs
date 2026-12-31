//! Reglas de "¿Cuánto me conoces?".
//!
//! La interfaz envía una [`Action`], el [`Engine`] cambia el estado y devuelve
//! una [`View`] lista para dibujar. Aquí no hay archivos, ventanas ni reloj.

pub mod cards;
mod engine;
pub mod packs;
mod state;
pub mod templates;
mod view;

pub use cards::{CardId, DeckId, Lang};
pub use engine::{Action, Engine, GameError, MAX_PLAYERS, MIN_PLAYERS};
pub use state::{ExtraCard, Outcome, Save, SAVE_VERSION};
pub use view::{GameView, PhaseView, StageName, View};
