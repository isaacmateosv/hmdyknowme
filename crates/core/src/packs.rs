//! Paquete de cartas descargable (`packs/cards.json` en el repositorio).
//! Llega de internet, así que se revisa todo antes de usarlo.

use crate::{cards::DeckId, state::ExtraCard};
use serde::Deserialize;
use std::{collections::HashSet, fmt};

pub const PACK_VERSION: u32 = 1;
pub const MAX_BYTES: usize = 512 * 1024;
const MAX_CARDS: usize = 3000;
const MAX_TEXT: usize = 160;

#[derive(Deserialize)]
struct Pack {
    version: u32,
    cards: Vec<ExtraCard>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackError {
    TooBig,
    BadFormat,
    /// Hace falta una versión más nueva de la app.
    TooNew,
    BadCard(u64),
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for PackError {}

/// Se acepta completo o se rechaza completo.
pub fn parse(json: &[u8]) -> Result<Vec<ExtraCard>, PackError> {
    if json.len() > MAX_BYTES {
        return Err(PackError::TooBig);
    }
    #[derive(Deserialize)]
    struct Header {
        version: u32,
    }
    let header: Header = serde_json::from_slice(json).map_err(|_| PackError::BadFormat)?;
    if header.version > PACK_VERSION {
        return Err(PackError::TooNew);
    }
    let pack: Pack = serde_json::from_slice(json).map_err(|_| PackError::BadFormat)?;
    if pack.version != PACK_VERSION || pack.cards.len() > MAX_CARDS {
        return Err(PackError::BadFormat);
    }
    let mut ids = HashSet::new();
    for card in &pack.cards {
        let ok = |text: &str| {
            text.trim() == text
                && (1..=MAX_TEXT).contains(&text.chars().count())
                && !text.chars().any(char::is_control)
        };
        if card.deck == DeckId::Own || !ok(&card.es) || !ok(&card.en) || !ids.insert(card.id) {
            return Err(PackError::BadCard(card.id));
        }
    }
    Ok(pack.cards)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{texts, Lang};

    #[test]
    fn the_published_pack_is_valid_and_new() {
        let cards = parse(include_bytes!("../../../packs/cards.json")).unwrap();
        for card in cards {
            assert!(
                !texts(Lang::Es, card.deck).contains(&card.es),
                "ya existe: {}",
                card.es
            );
        }
    }

    #[test]
    fn rejects_bad_packs() {
        let pack = |card: &str| parse(format!(r#"{{"version":1,"cards":[{card}]}}"#).as_bytes());
        let good = r#"{"id":1,"deck":"me","es":"a","en":"b"}"#;
        assert_eq!(pack(good).unwrap().len(), 1);
        assert_eq!(pack(&format!("{good},{good}")), Err(PackError::BadCard(1)));
        assert_eq!(
            pack(r#"{"id":2,"deck":"own","es":"a","en":"b"}"#),
            Err(PackError::BadCard(2))
        );
        assert_eq!(
            pack(r#"{"id":3,"deck":"me","es":" ","en":"b"}"#),
            Err(PackError::BadCard(3))
        );
        assert_eq!(
            parse(br#"{"version":9,"otro":true}"#),
            Err(PackError::TooNew)
        );
        assert_eq!(parse(b"<html>"), Err(PackError::BadFormat));
        assert_eq!(parse(&vec![b' '; MAX_BYTES + 1]), Err(PackError::TooBig));
    }
}
