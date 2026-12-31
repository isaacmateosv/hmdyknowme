//! Cartas que se arman al momento: una plantilla con huecos como `{place}`,
//! que se llenan con piezas al azar, y `{friend}`, con alguien de la partida.
//!
//! Plantillas y piezas se identifican por posición: agrega siempre al final.

use crate::cards::{CardId, DeckId, Lang};
use rand::{seq::IndexedRandom, Rng};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

const FRIEND: &str = "friend";

#[derive(Deserialize)]
struct Text {
    es: String,
    en: String,
}

impl Text {
    fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::Es => &self.es,
            Lang::En => &self.en,
        }
    }
}

#[derive(Deserialize)]
struct Template {
    deck: DeckId,
    #[serde(flatten)]
    text: Text,
}

impl Template {
    /// Huecos en orden de aparición, sin contar `{friend}`.
    fn slots(&self) -> Vec<&str> {
        names(&self.text.es).filter(|n| *n != FRIEND).collect()
    }
}

#[derive(Deserialize)]
struct Data {
    slots: HashMap<String, Vec<Text>>,
    templates: Vec<Template>,
}

static DATA: LazyLock<Data> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../cards/templates.json")).expect("plantillas válidas")
});

fn names(text: &str) -> impl Iterator<Item = &str> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
}

/// Todas las combinaciones de una plantilla, sin repetir pieza en huecos iguales.
fn combinations(template: &Template) -> Vec<(usize, usize)> {
    let slots = template.slots();
    let size = |i: usize| slots.get(i).map_or(1, |name| DATA.slots[*name].len());
    let same = slots.len() == 2 && slots[0] == slots[1];
    (0..size(0))
        .flat_map(|a| (0..size(1)).map(move |b| (a, b)))
        .filter(|(a, b)| !same || a != b)
        .collect()
}

/// Una carta nueva para el mazo, si queda alguna. Primero se elige la
/// plantilla, para que no dominen las que tienen más combinaciones.
pub(crate) fn pick(deck: DeckId, used: &HashSet<CardId>, rng: &mut impl Rng) -> Option<CardId> {
    let options: Vec<Vec<CardId>> = DATA
        .templates
        .iter()
        .enumerate()
        .filter(|(_, t)| t.deck == deck)
        .map(|(i, t)| {
            let all = combinations(t)
                .into_iter()
                .map(|(a, b)| CardId::Made(deck, i, a, b));
            all.filter(|id| !used.contains(id)).collect()
        })
        .filter(|ids: &Vec<_>| !ids.is_empty())
        .collect();
    options.choose(rng)?.choose(rng).copied()
}

pub(crate) fn names_someone(template: usize) -> bool {
    DATA.templates
        .get(template)
        .is_some_and(|t| names(&t.text.es).any(|n| n == FRIEND))
}

pub(crate) fn text(lang: Lang, template: usize, picks: [usize; 2], friend: &str) -> Option<String> {
    let template = DATA.templates.get(template)?;
    let mut text = template.text.get(lang).to_owned();
    for (slot, pick) in template.slots().into_iter().zip(picks) {
        let piece = DATA.slots[slot].get(pick)?.get(lang);
        text = text.replacen(&format!("{{{slot}}}"), piece, 1);
    }
    // Al final, para que un nombre con llaves no se tome como hueco
    Some(text.replace("{friend}", friend))
}

/// Cuántas cartas distintas se pueden armar, sin contar los nombres.
pub fn count() -> usize {
    DATA.templates.iter().map(|t| combinations(t).len()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_reads_well_in_both_languages() {
        for (i, t) in DATA.templates.iter().enumerate() {
            let sorted = |s: &str| {
                let mut v: Vec<_> = names(s).map(str::to_owned).collect();
                v.sort();
                v
            };
            assert_eq!(sorted(&t.text.es), sorted(&t.text.en), "{}", t.text.es);
            assert!(t.slots().len() <= 2);
            for (a, b) in combinations(t) {
                for lang in [Lang::Es, Lang::En] {
                    let text = text(lang, i, [a, b], "Ana").unwrap();
                    assert!(!text.contains(['{', '}']), "{text}");
                }
            }
        }
        assert!(count() > 500, "{}", count());
    }
}
