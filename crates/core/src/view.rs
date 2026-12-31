//! Lo que la interfaz necesita para dibujar, ya calculado y en el idioma activo.

use crate::{
    cards::{texts, CardId, DeckId, Lang},
    engine::deck_cards,
    state::*,
    templates,
};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    pub lang: Lang,
    pub names: Vec<String>,
    pub goal: Option<usize>,
    pub decks: Vec<DeckView>,
    pub own: Vec<OwnCard>,
    pub tales: Vec<TaleView>,
    pub game: Option<GameView>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DeckView {
    pub id: DeckId,
    pub enabled: bool,
    pub total: usize,
    pub unseen: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TaleView {
    pub id: u64,
    pub title: String,
    pub by: String,
    pub truth: bool,
    pub favorite: bool,
    /// Jugador de la partida actual que la contó.
    pub player: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    pub players: Vec<PlayerView>,
    pub reader: usize,
    pub goal: Option<usize>,
    pub last_lap: bool,
    pub rounds: usize,
    pub phase: PhaseView,
    pub last: Option<Outcome>,
    pub can_undo: bool,
    pub can_leave: bool,
    /// Ids de más a menos cartas.
    pub ranking: Vec<usize>,
    pub winners: Vec<usize>,
    pub bonds: Vec<Bond>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlayerView {
    pub id: usize,
    pub name: String,
    pub left: bool,
    pub points: usize,
    pub cards: Vec<WonCard>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WonCard {
    pub deck: DeckId,
    pub text: String,
    pub reader: usize,
}

/// Quién le acertó más cartas a `player`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Bond {
    pub player: usize,
    pub best: Vec<usize>,
    pub cards: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StageName {
    Question,
    Choose,
    Telling,
    Reveal,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PhaseView {
    Pass,
    Ask {
        deck: DeckId,
        text: String,
        stage: StageName,
        selected: Vec<usize>,
        /// Solo se conoce al revelar.
        truth: Option<bool>,
        title: String,
    },
    Over,
}

impl View {
    pub(crate) fn new(save: &Save, can_undo: bool) -> Self {
        let mut ids = DeckId::BUILT_IN.to_vec();
        if !save.own.is_empty() {
            ids.push(DeckId::Own);
        }
        let decks = ids.into_iter().map(|id| {
            let cards = deck_cards(save, id);
            DeckView {
                id,
                enabled: save.decks.contains(&id),
                total: cards.len(),
                unseen: cards.iter().filter(|c| !save.used.contains(c)).count(),
            }
        });
        let teller = |id| {
            let log = save.game.iter().flat_map(|g| &g.log);
            log.filter(|r| r.tale == Some(id)).map(|r| r.reader).next()
        };
        let tales = save.tales.iter().map(|t| TaleView {
            id: t.id,
            title: t.title.clone().unwrap_or_else(|| card_text(save, &t.card)),
            by: t.by.clone(),
            truth: t.truth,
            favorite: t.favorite,
            player: teller(t.id),
        });
        View {
            lang: save.lang,
            names: save.names.clone(),
            goal: save.goal,
            decks: decks.collect(),
            own: save.own.clone(),
            tales: tales.collect(),
            game: save.game.as_ref().map(|g| game_view(g, save, can_undo)),
        }
    }
}

fn card_text(save: &Save, card: &Card) -> String {
    match card.id {
        CardId::BuiltIn(deck, i) => texts(save.lang, deck).get(i).cloned(),
        CardId::Extra(_, id) => save
            .extra
            .iter()
            .find(|c| c.id == id)
            .map(|c| match save.lang {
                Lang::Es => c.es.clone(),
                Lang::En => c.en.clone(),
            }),
        CardId::Made(_, template, a, b) => templates::text(
            save.lang,
            template,
            [a, b],
            card.friend.as_deref().unwrap_or("?"),
        ),
        CardId::Own(_) => card.own_text.clone(),
    }
    .unwrap_or_default()
}

fn game_view(game: &Game, save: &Save, can_undo: bool) -> GameView {
    let players: Vec<PlayerView> = game
        .players
        .iter()
        .map(|p| {
            let won = game.log.iter().filter(|r| r.winners.contains(&p.id));
            let cards: Vec<_> = won
                .map(|r| WonCard {
                    deck: r.card.id.deck(),
                    text: card_text(save, &r.card),
                    reader: r.reader,
                })
                .collect();
            PlayerView {
                id: p.id,
                name: p.name.clone(),
                left: p.left,
                points: cards.len(),
                cards,
            }
        })
        .collect();

    let mut ranked: Vec<&PlayerView> = players.iter().filter(|p| !p.left || p.points > 0).collect();
    ranked.sort_by_key(|p| std::cmp::Reverse(p.points));
    let top = ranked.first().map_or(0, |p| p.points);
    let winners = ranked
        .iter()
        .filter(|p| top > 0 && p.points == top)
        .map(|p| p.id)
        .collect();

    let phase = match &game.phase {
        Phase::Pass => PhaseView::Pass,
        Phase::Over => PhaseView::Over,
        Phase::Ask {
            card,
            stage,
            selected,
        } => {
            let (stage, truth, title) = match stage {
                Stage::Question => (StageName::Question, None, String::new()),
                Stage::Choose => (StageName::Choose, None, String::new()),
                Stage::Telling { .. } => (StageName::Telling, None, String::new()),
                Stage::Reveal { truth, title } => (StageName::Reveal, Some(*truth), title.clone()),
            };
            PhaseView::Ask {
                deck: card.id.deck(),
                text: card_text(save, card),
                stage,
                selected: selected.clone(),
                truth,
                title,
            }
        }
    };

    GameView {
        ranking: ranked.iter().map(|p| p.id).collect(),
        winners,
        bonds: bonds(game),
        reader: game.reader().id,
        goal: game.goal,
        last_lap: game.goal_reached(),
        rounds: game.log.len(),
        last: game.last.clone(),
        can_undo,
        can_leave: game.phase != Phase::Over && game.active().count() > crate::MIN_PLAYERS,
        players,
        phase,
    }
}

fn bonds(game: &Game) -> Vec<Bond> {
    let bond = |player: usize| {
        // La carta que alguien gana con su propia anécdota no dice nada de los demás
        let hits: Vec<usize> = (0..game.players.len())
            .map(|other| {
                let rounds = game
                    .log
                    .iter()
                    .filter(|r| r.reader == player && other != player);
                rounds.filter(|r| r.winners.contains(&other)).count()
            })
            .collect();
        let cards = hits.iter().copied().max().unwrap_or(0);
        (cards > 0).then(|| Bond {
            player,
            best: (0..hits.len()).filter(|i| hits[*i] == cards).collect(),
            cards,
        })
    };
    game.players.iter().filter_map(|p| bond(p.id)).collect()
}
