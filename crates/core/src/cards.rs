//! Mazos y textos. Una carta se identifica por mazo y posición, así que
//! `es.json` y `en.json` deben tener el mismo orden.

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::LazyLock};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Es,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeckId {
    Me,
    Would,
    Who,
    Memories,
    Heart,
    Silly,
    /// ¿Verdad o cuento?
    Tale,
    /// Cartas escritas por el grupo.
    Own,
}

impl DeckId {
    pub const BUILT_IN: [DeckId; 7] = [
        DeckId::Me,
        DeckId::Would,
        DeckId::Who,
        DeckId::Memories,
        DeckId::Heart,
        DeckId::Silly,
        DeckId::Tale,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CardId {
    BuiltIn(DeckId, usize),
    Own(u64),
    /// Carta descargada del repositorio.
    Extra(DeckId, u64),
    /// Carta armada con una plantilla y sus dos piezas (ver `templates`).
    Made(DeckId, usize, usize, usize),
}

impl CardId {
    pub fn deck(self) -> DeckId {
        match self {
            CardId::BuiltIn(deck, _) | CardId::Extra(deck, _) | CardId::Made(deck, ..) => deck,
            CardId::Own(_) => DeckId::Own,
        }
    }
}

type Texts = HashMap<DeckId, Vec<String>>;

static ES: LazyLock<Texts> = LazyLock::new(|| parse(include_str!("../cards/es.json")));
static EN: LazyLock<Texts> = LazyLock::new(|| parse(include_str!("../cards/en.json")));

fn parse(json: &str) -> Texts {
    serde_json::from_str(json).expect("las cartas incluidas son JSON válido")
}

pub fn texts(lang: Lang, deck: DeckId) -> &'static [String] {
    let all = match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
    };
    all.get(&deck).map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn both_languages_have_the_same_cards() {
        for deck in DeckId::BUILT_IN {
            let (es, en) = (texts(Lang::Es, deck), texts(Lang::En, deck));
            assert!(!es.is_empty(), "{deck:?} está vacío");
            assert_eq!(es.len(), en.len(), "{deck:?} no coincide entre idiomas");
        }
    }

    #[test]
    fn no_blank_or_repeated_cards() {
        for lang in [Lang::Es, Lang::En] {
            let mut seen = HashSet::new();
            for text in DeckId::BUILT_IN.iter().flat_map(|d| texts(lang, *d)) {
                assert!(!text.trim().is_empty());
                assert!(seen.insert(text), "carta repetida: {text}");
            }
        }
    }
}
