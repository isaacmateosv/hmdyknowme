use crate::{
    cards::{texts, CardId, DeckId, Lang},
    state::*,
    view::View,
};
use rand::{rngs::StdRng, seq::IndexedRandom, SeedableRng};
use serde::{Deserialize, Serialize};
use std::fmt;

pub const MIN_PLAYERS: usize = 3;
pub const MAX_PLAYERS: usize = 12;
const MAX_NAME: usize = 16;
const MAX_TITLE: usize = 60;
const MAX_OWN_TEXT: usize = 160;
const MAX_OWN_CARDS: usize = 500;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    // Preparación
    SetLang {
        lang: Lang,
    },
    AddName {
        name: String,
    },
    RemoveName {
        index: usize,
    },
    ToggleDeck {
        deck: DeckId,
    },
    SetGoal {
        goal: Option<usize>,
    },
    AddOwn {
        text: String,
    },
    DeleteOwn {
        id: u64,
    },
    // Partida
    Start,
    Draw,
    ToggleWinner {
        player: usize,
    },
    /// `None` vuelve a la elección secreta.
    Choose {
        truth: Option<bool>,
    },
    Reveal,
    SetTitle {
        title: String,
    },
    Give,
    Undo,
    Join {
        name: String,
    },
    Leave {
        player: usize,
    },
    Finish,
    KeepPlaying,
    NewGame,
    // Anecdotario
    ToggleFavorite {
        tale: u64,
    },
    DeleteTale {
        tale: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameError {
    Empty,
    DuplicateName,
    TooManyPlayers,
    NotEnoughPlayers,
    TooManyCards,
    /// La acción no corresponde al momento de la partida.
    NotNow,
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for GameError {}

type Result<T = ()> = std::result::Result<T, GameError>;

pub struct Engine {
    save: Save,
    /// Partida justo antes de repartir la última carta.
    undo: Option<Game>,
    rng: StdRng,
}

impl Engine {
    pub fn new(save: Save) -> Self {
        Self::with_rng(save, StdRng::from_os_rng())
    }

    /// Barajado reproducible, para pruebas.
    pub fn seeded(save: Save, seed: u64) -> Self {
        Self::with_rng(save, StdRng::seed_from_u64(seed))
    }

    fn with_rng(mut save: Save, rng: StdRng) -> Self {
        sanitize(&mut save);
        Engine {
            save,
            undo: None,
            rng,
        }
    }

    pub fn save(&self) -> &Save {
        &self.save
    }

    pub fn view(&self) -> View {
        View::new(&self.save, self.undo.is_some())
    }

    /// Si devuelve error, el estado queda como estaba.
    pub fn dispatch(&mut self, action: Action) -> Result<View> {
        match action {
            Action::SetLang { lang } => self.save.lang = lang,
            Action::AddName { name } => {
                let name = new_name(&name, self.save.names.iter())?;
                self.save.names.push(name);
            }
            Action::RemoveName { index } => {
                if index >= self.save.names.len() {
                    return Err(GameError::NotNow);
                }
                self.save.names.remove(index);
            }
            Action::ToggleDeck { deck } => self.toggle_deck(deck),
            Action::SetGoal { goal } => self.save.goal = goal.filter(|g| *g > 0),
            Action::AddOwn { text } => self.add_own(&text)?,
            Action::DeleteOwn { id } => self.delete_own(id),
            Action::Start => self.start()?,
            Action::Draw => self.draw()?,
            Action::ToggleWinner { player } => self.toggle_winner(player)?,
            Action::Choose { truth } => self.choose(truth)?,
            Action::Reveal => self.reveal()?,
            Action::SetTitle { title } => match self.stage()? {
                Stage::Reveal { title: current, .. } => *current = clip(&title, MAX_TITLE),
                _ => return Err(GameError::NotNow),
            },
            Action::Give => self.give()?,
            Action::Undo => self.undo()?,
            Action::Join { name } => self.join(&name)?,
            Action::Leave { player } => self.leave(player)?,
            Action::Finish => {
                self.game()?.phase = Phase::Over;
                self.undo = None;
            }
            Action::KeepPlaying => {
                let game = self.game()?;
                if game.phase != Phase::Over {
                    return Err(GameError::NotNow);
                }
                game.phase = Phase::Pass;
                game.goal = None;
                game.last = None;
                self.undo = None;
            }
            Action::NewGame => {
                self.save.game = None;
                self.undo = None;
            }
            Action::ToggleFavorite { tale } => self.toggle_favorite(tale),
            Action::DeleteTale { tale } => self.save.tales.retain(|t| t.id != tale),
        }
        Ok(self.view())
    }

    fn game(&mut self) -> Result<&mut Game> {
        self.save.game.as_mut().ok_or(GameError::NotNow)
    }

    fn stage(&mut self) -> Result<&mut Stage> {
        match &mut self.game()?.phase {
            Phase::Ask { stage, .. } => Ok(stage),
            _ => Err(GameError::NotNow),
        }
    }

    fn next_id(&mut self) -> u64 {
        let id = self.save.next_id;
        self.save.next_id += 1;
        id
    }

    fn toggle_deck(&mut self, deck: DeckId) {
        let decks = &mut self.save.decks;
        if !decks.contains(&deck) {
            decks.push(deck);
        } else if decks.len() > 1 {
            decks.retain(|d| *d != deck); // siempre queda al menos uno
        }
    }

    fn add_own(&mut self, text: &str) -> Result {
        let text = clip(text, MAX_OWN_TEXT);
        if text.is_empty() {
            return Err(GameError::Empty);
        }
        if self.save.own.len() >= MAX_OWN_CARDS {
            return Err(GameError::TooManyCards);
        }
        let id = self.next_id();
        self.save.own.insert(0, OwnCard { id, text });
        if !self.save.decks.contains(&DeckId::Own) {
            self.save.decks.push(DeckId::Own);
        }
        Ok(())
    }

    fn delete_own(&mut self, id: u64) {
        self.save.own.retain(|c| c.id != id);
        self.save.used.remove(&CardId::Own(id));
        if self.save.own.is_empty() {
            self.save.decks.retain(|d| *d != DeckId::Own);
            if self.save.decks.is_empty() {
                self.save.decks.push(DeckId::Me);
            }
        }
    }

    fn start(&mut self) -> Result {
        if self.save.names.len() < MIN_PLAYERS {
            return Err(GameError::NotEnoughPlayers);
        }
        let players = self.save.names.iter().enumerate();
        self.save.game = Some(Game {
            players: players
                .map(|(id, name)| Player {
                    id,
                    name: name.clone(),
                    left: false,
                })
                .collect(),
            turn: 0,
            phase: Phase::Pass,
            log: vec![],
            goal: self.save.goal,
            last: None,
        });
        self.undo = None;
        Ok(())
    }

    /// Saca una carta al llegar el turno, o la cambia si ya había una.
    fn draw(&mut self) -> Result {
        let game = self.save.game.as_ref().ok_or(GameError::NotNow)?;
        let current = match &game.phase {
            Phase::Pass => game.log.last().map(|r| r.card.id),
            Phase::Ask {
                card,
                stage: Stage::Question | Stage::Choose,
                ..
            } => Some(card.id),
            _ => return Err(GameError::NotNow),
        };
        let id = self.pick(current);
        self.save.used.insert(id);
        let own_text = match id {
            CardId::Own(own) => self
                .save
                .own
                .iter()
                .find(|c| c.id == own)
                .map(|c| c.text.clone()),
            CardId::BuiltIn(..) => None,
        };
        self.game()?.phase = Phase::Ask {
            card: Card { id, own_text },
            stage: Stage::first_for(id.deck()),
            selected: vec![],
        };
        Ok(())
    }

    /// Elige primero el mazo y luego la carta, para que ninguno domine por
    /// tamaño. Las anécdotas pesan el doble y se evita repetir mazo seguido.
    fn pick(&mut self, current: Option<CardId>) -> CardId {
        let mut pools = self.pools(|id| !self.save.used.contains(&id));
        if pools.is_empty() {
            self.save.used.clear();
            pools = self.pools(|id| Some(id) != current);
        }
        if pools.is_empty() {
            pools = self.pools(|_| true); // una sola carta en total
        }
        if let Some(current) = current {
            if pools.iter().any(|p| p[0].deck() != current.deck()) {
                pools.retain(|p| p[0].deck() != current.deck());
            }
        }
        let pool = pools
            .choose_weighted(&mut self.rng, |p| {
                if p[0].deck() == DeckId::Tale {
                    2
                } else {
                    1
                }
            })
            .expect("siempre hay un mazo con cartas");
        *pool
            .choose(&mut self.rng)
            .expect("los mazos vacíos se descartan")
    }

    fn pools(&self, keep: impl Fn(CardId) -> bool) -> Vec<Vec<CardId>> {
        let decks = self.save.decks.iter();
        decks
            .map(|deck| {
                deck_cards(&self.save, *deck)
                    .into_iter()
                    .filter(|id| keep(*id))
                    .collect()
            })
            .filter(|pool: &Vec<_>| !pool.is_empty())
            .collect()
    }

    fn toggle_winner(&mut self, player: usize) -> Result {
        let game = self.game()?;
        if player == game.reader().id || !game.active().any(|p| p.id == player) {
            return Err(GameError::NotNow);
        }
        match &mut game.phase {
            Phase::Ask {
                stage: Stage::Question | Stage::Reveal { .. },
                selected,
                ..
            } => {
                match selected.iter().position(|p| *p == player) {
                    Some(at) => drop(selected.remove(at)),
                    None => selected.push(player),
                }
                Ok(())
            }
            _ => Err(GameError::NotNow),
        }
    }

    fn choose(&mut self, choice: Option<bool>) -> Result {
        let stage = self.stage()?;
        *stage = match (&stage, choice) {
            (Stage::Choose, Some(truth)) => Stage::Telling { truth },
            (Stage::Telling { .. }, None) => Stage::Choose,
            _ => return Err(GameError::NotNow),
        };
        Ok(())
    }

    fn reveal(&mut self) -> Result {
        let stage = self.stage()?;
        let Stage::Telling { truth } = *stage else {
            return Err(GameError::NotNow);
        };
        *stage = Stage::Reveal {
            truth,
            title: String::new(),
        };
        Ok(())
    }

    fn give(&mut self) -> Result {
        let before = self.game()?.clone();
        let Phase::Ask {
            card,
            stage,
            selected,
        } = before.phase.clone()
        else {
            return Err(GameError::NotNow);
        };
        let reader = before.reader().clone();
        let (winners, outcome, tale) = match stage {
            Stage::Question if selected.is_empty() => (vec![], Outcome::Nobody, None),
            Stage::Question => (selected.clone(), Outcome::Won { players: selected }, None),
            Stage::Reveal { truth, title } => {
                let id = self.next_id();
                let title = clip(&title, MAX_TITLE);
                let tale = Tale {
                    id,
                    title: (!title.is_empty()).then_some(title),
                    card: card.clone(),
                    by: reader.name,
                    truth,
                    favorite: false,
                };
                self.save.tales.insert(0, tale);
                if selected.is_empty() {
                    // Engañó a todo el grupo: se queda con la carta
                    (
                        vec![reader.id],
                        Outcome::Fooled { player: reader.id },
                        Some(id),
                    )
                } else {
                    (
                        selected.clone(),
                        Outcome::Won { players: selected },
                        Some(id),
                    )
                }
            }
            _ => return Err(GameError::NotNow),
        };
        let game = self.game()?;
        game.log.push(Round {
            reader: reader.id,
            winners,
            card,
            tale,
        });
        game.last = Some(outcome);
        advance(game);
        self.undo = Some(before);
        Ok(())
    }

    fn undo(&mut self) -> Result {
        let before = self.undo.take().ok_or(GameError::NotNow)?;
        let tale = self.game()?.log.last().and_then(|r| r.tale);
        self.save.tales.retain(|t| Some(t.id) != tale);
        self.save.game = Some(before);
        Ok(())
    }

    fn join(&mut self, name: &str) -> Result {
        let game = self.game()?;
        if game.phase == Phase::Over {
            return Err(GameError::NotNow);
        }
        let name = new_name(name, game.active().map(|p| &p.name))?;
        let id = game.players.len();
        game.players.push(Player {
            id,
            name,
            left: false,
        });
        self.undo = None;
        Ok(())
    }

    fn leave(&mut self, player: usize) -> Result {
        let game = self.game()?;
        if game.phase == Phase::Over || !game.active().any(|p| p.id == player) {
            return Err(GameError::NotNow);
        }
        if game.active().count() <= MIN_PLAYERS {
            return Err(GameError::NotEnoughPlayers);
        }
        let was_reading = game.reader().id == player;
        game.players[player].left = true;
        game.last = None;
        if let Phase::Ask { selected, .. } = &mut game.phase {
            selected.retain(|p| *p != player);
        }
        if was_reading {
            advance(game);
        }
        self.undo = None;
        Ok(())
    }

    /// Solo una favorita entre las anécdotas de la partida actual.
    fn toggle_favorite(&mut self, id: u64) {
        let tonight: Vec<u64> = self
            .save
            .game
            .iter()
            .flat_map(|g| g.log.iter().filter_map(|r| r.tale))
            .collect();
        for tale in self
            .save
            .tales
            .iter_mut()
            .filter(|t| tonight.contains(&t.id))
        {
            tale.favorite = tale.id == id && !tale.favorite;
        }
    }
}

/// Pasa el turno. La partida solo termina al cerrar la vuelta, para que todos
/// lean la misma cantidad de cartas.
fn advance(game: &mut Game) {
    let mut wrapped = false;
    loop {
        game.turn += 1;
        if game.turn >= game.players.len() {
            game.turn = 0;
            wrapped = true;
        }
        if !game.players[game.turn].left {
            break;
        }
    }
    game.phase = if wrapped && game.goal_reached() {
        Phase::Over
    } else {
        Phase::Pass
    };
}

pub(crate) fn deck_cards(save: &Save, deck: DeckId) -> Vec<CardId> {
    if deck == DeckId::Own {
        save.own.iter().map(|c| CardId::Own(c.id)).collect()
    } else {
        (0..texts(Lang::Es, deck).len())
            .map(|i| CardId::BuiltIn(deck, i))
            .collect()
    }
}

fn clip(text: &str, max: usize) -> String {
    text.trim()
        .chars()
        .take(max)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

fn new_name<'a>(name: &str, taken: impl Iterator<Item = &'a String>) -> Result<String> {
    let name = clip(name, MAX_NAME);
    if name.is_empty() {
        return Err(GameError::Empty);
    }
    let mut count = 0;
    for other in taken {
        if other.to_lowercase() == name.to_lowercase() {
            return Err(GameError::DuplicateName);
        }
        count += 1;
    }
    if count >= MAX_PLAYERS {
        return Err(GameError::TooManyPlayers);
    }
    Ok(name)
}

/// Un archivo guardado puede venir editado o dañado: aquí se garantiza lo que
/// el resto del código da por hecho.
fn sanitize(save: &mut Save) {
    let game_ok = save.game.as_ref().is_none_or(|g| {
        let known = |id: &usize| *id < g.players.len();
        g.players.iter().enumerate().all(|(i, p)| p.id == i)
            && g.players.get(g.turn).is_some_and(|p| !p.left)
            && g.log
                .iter()
                .all(|r| known(&r.reader) && r.winners.iter().all(known))
            && match &g.last {
                Some(Outcome::Won { players }) => players.iter().all(known),
                Some(Outcome::Fooled { player }) => known(player),
                _ => true,
            }
            && match &g.phase {
                Phase::Ask { selected, .. } => selected.iter().all(known),
                _ => true,
            }
    });
    if !game_ok {
        save.game = None;
    }
    if save.own.is_empty() {
        save.decks.retain(|d| *d != DeckId::Own);
    }
    if save.decks.is_empty() {
        save.decks = DeckId::BUILT_IN.to_vec();
    }
    let ids = save
        .own
        .iter()
        .map(|c| c.id)
        .chain(save.tales.iter().map(|t| t.id));
    save.next_id = save
        .next_id
        .max(ids.max().map_or(1, |id| id.saturating_add(1)));
    save.version = SAVE_VERSION;
}
