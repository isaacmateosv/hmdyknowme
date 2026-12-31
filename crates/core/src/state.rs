//! Lo que se guarda en disco.

use crate::cards::{CardId, DeckId, Lang};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const SAVE_VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Save {
    pub version: u32,
    pub lang: Lang,
    pub names: Vec<String>,
    pub decks: Vec<DeckId>,
    /// Cartas para ganar; `None` es partida libre.
    pub goal: Option<usize>,
    pub used: HashSet<CardId>,
    pub own: Vec<OwnCard>,
    /// Cartas descargadas del repositorio.
    pub extra: Vec<ExtraCard>,
    pub tales: Vec<Tale>,
    pub next_id: u64,
    pub game: Option<Game>,
}

impl Default for Save {
    fn default() -> Self {
        Save {
            version: SAVE_VERSION,
            lang: Lang::Es,
            names: vec![],
            decks: DeckId::BUILT_IN.to_vec(),
            goal: Some(5),
            used: HashSet::new(),
            own: vec![],
            extra: vec![],
            tales: vec![],
            next_id: 1,
            game: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnCard {
    pub id: u64,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExtraCard {
    pub id: u64,
    pub deck: DeckId,
    pub es: String,
    pub en: String,
}

/// El texto propio y el nombre mencionado viajan con la carta para que no
/// cambien si alguien borra la carta o deja la partida.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: CardId,
    pub own_text: Option<String>,
    #[serde(default)]
    pub friend: Option<String>,
}

/// Una anécdota del anecdotario.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tale {
    pub id: u64,
    pub title: Option<String>,
    pub card: Card,
    pub by: String,
    pub truth: bool,
    pub favorite: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub id: usize,
    pub name: String,
    pub left: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub players: Vec<Player>,
    /// Posición en `players` de quien lee.
    pub turn: usize,
    pub phase: Phase,
    pub log: Vec<Round>,
    pub goal: Option<usize>,
    /// Aviso sobre la última carta repartida.
    pub last: Option<Outcome>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// El celular va de camino a quien lee.
    Pass,
    Ask {
        card: Card,
        stage: Stage,
        selected: Vec<usize>,
    },
    Over,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    Question,
    /// Anécdota: elegir en secreto verdad o cuento.
    Choose,
    Telling {
        truth: bool,
    },
    Reveal {
        truth: bool,
        title: String,
    },
}

impl Stage {
    pub fn first_for(deck: DeckId) -> Self {
        if deck == DeckId::Tale {
            Stage::Choose
        } else {
            Stage::Question
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Round {
    pub reader: usize,
    pub winners: Vec<usize>,
    pub card: Card,
    /// Id de la anécdota, si la carta era de ese mazo.
    pub tale: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Outcome {
    Won { players: Vec<usize> },
    Nobody,
    Fooled { player: usize },
}

impl Game {
    pub fn active(&self) -> impl Iterator<Item = &Player> {
        self.players.iter().filter(|p| !p.left)
    }
    pub fn points(&self, player: usize) -> usize {
        self.log
            .iter()
            .filter(|r| r.winners.contains(&player))
            .count()
    }
    pub fn reader(&self) -> &Player {
        &self.players[self.turn]
    }
    pub fn goal_reached(&self) -> bool {
        self.goal
            .is_some_and(|goal| self.active().any(|p| self.points(p.id) >= goal))
    }
}
