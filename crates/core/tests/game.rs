use cmc_core::*;
use std::collections::HashSet;

fn table(decks: &[DeckId], goal: Option<usize>, names: &[&str]) -> Engine {
    let save = Save {
        decks: decks.to_vec(),
        goal,
        ..Save::default()
    };
    let mut e = Engine::seeded(save, 7);
    for name in names {
        e.dispatch(Action::AddName {
            name: (*name).into(),
        })
        .unwrap();
    }
    e.dispatch(Action::Start).unwrap();
    e
}
fn trio(decks: &[DeckId], goal: Option<usize>) -> Engine {
    table(decks, goal, &["Ana", "Luis", "Sofi"])
}
fn go(e: &mut Engine, a: Action) -> GameView {
    e.dispatch(a).unwrap().game.unwrap()
}
fn round(e: &mut Engine, winners: &[usize]) -> GameView {
    go(e, Action::Draw);
    for player in winners {
        go(e, Action::ToggleWinner { player: *player });
    }
    go(e, Action::Give)
}
fn points(g: &GameView) -> Vec<usize> {
    g.players.iter().map(|p| p.points).collect()
}
fn ask(g: &GameView) -> (DeckId, String, StageName, Option<bool>) {
    match &g.phase {
        PhaseView::Ask {
            deck,
            text,
            stage,
            truth,
            ..
        } => (*deck, text.clone(), *stage, *truth),
        other => panic!("se esperaba una carta: {other:?}"),
    }
}

#[test]
fn needs_three_different_names() {
    let mut e = Engine::seeded(Save::default(), 1);
    for name in ["Ana", "  Luis "] {
        e.dispatch(Action::AddName { name: name.into() }).unwrap();
    }
    assert_eq!(e.dispatch(Action::Start), Err(GameError::NotEnoughPlayers));
    let add = |n: &str| Action::AddName { name: n.into() };
    assert_eq!(e.dispatch(add("LUIS")), Err(GameError::DuplicateName));
    assert_eq!(e.dispatch(add("  ")), Err(GameError::Empty));
    assert_eq!(e.view().names, ["Ana", "Luis"]);
    for i in 2..MAX_PLAYERS {
        e.dispatch(add(&format!("p{i}"))).unwrap();
    }
    assert_eq!(e.dispatch(add("uno más")), Err(GameError::TooManyPlayers));
}

#[test]
fn turns_rotate_and_several_can_win() {
    let mut e = trio(&[DeckId::Me], None);
    let g = round(&mut e, &[1, 2]);
    assert_eq!((g.reader, points(&g)), (1, vec![0, 1, 1]));
    let g = round(&mut e, &[]);
    assert_eq!((g.reader, g.last), (2, Some(Outcome::Nobody)));
}

#[test]
fn reader_cannot_win_their_own_question() {
    let mut e = trio(&[DeckId::Me], None);
    go(&mut e, Action::Draw);
    assert_eq!(
        e.dispatch(Action::ToggleWinner { player: 0 }),
        Err(GameError::NotNow)
    );
    assert_eq!(
        e.dispatch(Action::ToggleWinner { player: 99 }),
        Err(GameError::NotNow)
    );
}

#[test]
fn goal_ends_the_game_only_after_a_full_lap() {
    let mut e = trio(&[DeckId::Me], Some(1));
    let g = round(&mut e, &[1]);
    assert!(g.last_lap && g.phase == PhaseView::Pass);
    round(&mut e, &[]);
    let g = round(&mut e, &[1]);
    assert_eq!(g.phase, PhaseView::Over);
    assert_eq!(g.winners, [1]);
    let g = go(&mut e, Action::KeepPlaying);
    assert_eq!((g.phase, g.goal), (PhaseView::Pass, None));
}

#[test]
fn undo_restores_the_card_and_the_album() {
    let mut e = trio(&[DeckId::Tale], None);
    go(&mut e, Action::Draw);
    go(&mut e, Action::Choose { truth: Some(true) });
    let shown = go(&mut e, Action::Reveal);
    go(&mut e, Action::Give);
    assert_eq!(e.view().tales.len(), 1);
    let g = go(&mut e, Action::Undo);
    assert_eq!(g.phase, shown.phase);
    assert!(e.view().tales.is_empty());
    assert_eq!(e.dispatch(Action::Undo), Err(GameError::NotNow));
}

#[test]
fn tale_keeps_the_secret_and_rewards_a_perfect_bluff() {
    let mut e = trio(&[DeckId::Tale], None);
    assert_eq!(ask(&go(&mut e, Action::Draw)).2, StageName::Choose);
    assert_eq!(e.dispatch(Action::Give), Err(GameError::NotNow));
    let g = go(&mut e, Action::Choose { truth: Some(false) });
    assert_eq!(
        (ask(&g).2, ask(&g).3),
        (StageName::Telling, None),
        "no se filtra la respuesta"
    );
    assert_eq!(ask(&go(&mut e, Action::Reveal)).3, Some(false));
    go(
        &mut e,
        Action::SetTitle {
            title: " El ganso ".into(),
        },
    );
    let g = go(&mut e, Action::Give);
    assert_eq!(points(&g), [1, 0, 0]);
    assert_eq!(g.last, Some(Outcome::Fooled { player: 0 }));
    assert!(
        g.bonds.is_empty(),
        "ganar con la propia anécdota no es un vínculo"
    );
    let tale = &e.view().tales[0];
    assert_eq!(
        (tale.title.as_str(), tale.truth, tale.player),
        ("El ganso", false, Some(0))
    );
}

#[test]
fn cards_do_not_repeat_until_the_deck_runs_out() {
    let mut e = trio(&[DeckId::Me], None);
    let mut seen = HashSet::new();
    let mut fixed = 0;
    while fixed < 50 {
        let text = ask(&go(&mut e, Action::Draw)).1;
        fixed += usize::from(cards::texts(Lang::Es, DeckId::Me).contains(&text));
        assert!(seen.insert(text), "repetida antes de tiempo");
    }
    assert!(seen.len() > 60, "las plantillas agregan variedad");
    for _ in 0..1000 {
        assert!(!ask(&go(&mut e, Action::Draw)).1.is_empty()); // nunca se acaba
    }
}

#[test]
fn made_cards_name_someone_else_and_translate() {
    let mut e = table(&[DeckId::Heart], None, &["Ana", "Luis", "Sofi"]);
    let mut named = 0;
    for _ in 0..60 {
        let text = ask(&go(&mut e, Action::Draw)).1;
        assert!(
            !text.contains("Ana"),
            "quien lee no se nombra a sí mismo: {text}"
        );
        if text.contains("Luis") || text.contains("Sofi") {
            named += 1;
            let en = ask(&go(&mut e, Action::SetLang { lang: Lang::En })).1;
            assert!(en != text && (en.contains("Luis") || en.contains("Sofi")));
            go(&mut e, Action::SetLang { lang: Lang::Es });
        }
    }
    assert!(named > 0);
}

#[test]
fn packs_add_cards_without_losing_progress() {
    let mut e = trio(&[DeckId::Me], None);
    let card = |id, es: &str| ExtraCard {
        id,
        deck: DeckId::Me,
        es: es.into(),
        en: "x".into(),
    };
    assert_eq!(e.add_pack(vec![card(1, "uno"), card(2, "dos")]), 2);
    assert_eq!(e.add_pack(vec![card(2, "dos mejor"), card(3, "tres")]), 1);
    assert_eq!(e.view().decks[0].total, 53);
    let seen: HashSet<_> = (0..200).map(|_| ask(&go(&mut e, Action::Draw)).1).collect();
    for text in ["uno", "dos mejor", "tres"] {
        assert!(seen.contains(text), "{text}");
    }
}

#[test]
fn own_cards_can_be_pasted_as_a_list() {
    let mut e = Engine::seeded(Save::default(), 1);
    let add = |text: &str| Action::AddOwn { text: text.into() };
    e.dispatch(add("¿Uno?\n\n  ¿Dos?  \r\n¿Tres?")).unwrap();
    e.dispatch(add("¿Dos?\n¿Cuatro?")).unwrap();
    let texts: Vec<String> = e.view().own.into_iter().map(|c| c.text).collect();
    assert_eq!(texts, ["¿Cuatro?", "¿Tres?", "¿Dos?", "¿Uno?"]);
    assert_eq!(e.dispatch(add(" \n ")), Err(GameError::Empty));
}

#[test]
fn consecutive_cards_change_deck_when_possible() {
    let mut e = trio(&[DeckId::Me, DeckId::Silly, DeckId::Heart], None);
    let mut last = None;
    for _ in 0..40 {
        let deck = ask(&go(&mut e, Action::Draw)).0;
        assert_ne!(last, Some(deck));
        last = Some(deck);
        go(&mut e, Action::Give);
    }
}

#[test]
fn language_changes_the_same_card() {
    let mut e = trio(&[DeckId::Me], None);
    let fixed = |t: &String| cards::texts(Lang::Es, DeckId::Me).contains(t);
    let mut es = ask(&go(&mut e, Action::Draw)).1;
    while !fixed(&es) {
        es = ask(&go(&mut e, Action::Draw)).1;
    }
    let en = ask(&go(&mut e, Action::SetLang { lang: Lang::En })).1;
    let at = |lang, t: &String| cards::texts(lang, DeckId::Me).iter().position(|x| x == t);
    assert_eq!(at(Lang::Es, &es).unwrap(), at(Lang::En, &en).unwrap());
}

#[test]
fn people_can_join_and_leave() {
    let mut e = trio(&[DeckId::Me], None);
    assert_eq!(
        e.dispatch(Action::Leave { player: 0 }),
        Err(GameError::NotEnoughPlayers)
    );
    go(&mut e, Action::Join { name: "Eva".into() });
    go(&mut e, Action::Draw);
    let g = go(&mut e, Action::Leave { player: 0 });
    assert_eq!(
        (g.reader, g.phase),
        (1, PhaseView::Pass),
        "se fue quien leía"
    );
    round(&mut e, &[2]);
    round(&mut e, &[3]);
    let g = round(&mut e, &[1]);
    assert_eq!(g.reader, 1, "salta a quien se fue");
}

#[test]
fn bonds_show_who_knows_whom() {
    let mut e = trio(&[DeckId::Me], None);
    for winners in [[1], [0], [0], [1], [2], [0]] {
        round(&mut e, &winners);
    }
    let bonds = e.view().game.unwrap().bonds;
    let of = |p: usize| bonds.iter().find(|b| b.player == p).unwrap();
    assert_eq!((of(0).best.clone(), of(0).cards), (vec![1], 2));
    assert_eq!((of(1).best.clone(), of(1).cards), (vec![0, 2], 1));
}

#[test]
fn own_cards_survive_deletion_mid_game() {
    let mut e = trio(&[DeckId::Me], None);
    e.dispatch(Action::AddOwn {
        text: "¿Y el ganso?".into(),
    })
    .unwrap();
    e.dispatch(Action::ToggleDeck { deck: DeckId::Me }).unwrap();
    assert_eq!(ask(&go(&mut e, Action::Draw)).1, "¿Y el ganso?");
    go(&mut e, Action::Draw); // un mazo de una sola carta no se cuelga
    let id = e.view().own[0].id;
    let g = go(&mut e, Action::DeleteOwn { id });
    assert_eq!(ask(&g).1, "¿Y el ganso?");
    go(&mut e, Action::Draw); // y al borrar el último mazo sigue habiendo cartas
}

#[test]
fn only_one_favorite_per_night() {
    let mut e = trio(&[DeckId::Tale], None);
    for _ in 0..2 {
        go(&mut e, Action::Draw);
        go(&mut e, Action::Choose { truth: Some(true) });
        go(&mut e, Action::Reveal);
        go(&mut e, Action::Give);
    }
    let ids: Vec<u64> = e.view().tales.iter().map(|t| t.id).collect();
    for id in &ids {
        e.dispatch(Action::ToggleFavorite { tale: *id }).unwrap();
    }
    let favs: Vec<bool> = e.view().tales.iter().map(|t| t.favorite).collect();
    assert_eq!(favs, [false, true]);
}

#[test]
fn a_saved_game_resumes_where_it_was() {
    let mut e = trio(&[DeckId::Tale], Some(3));
    go(&mut e, Action::Draw);
    go(&mut e, Action::Choose { truth: Some(true) });
    let json = serde_json::to_string(e.save()).unwrap();
    let mut again = Engine::seeded(serde_json::from_str(&json).unwrap(), 9);
    assert_eq!(again.view(), e.view());
    go(&mut again, Action::Reveal);
}

#[test]
fn a_tampered_save_does_not_crash() {
    let mut e = trio(&[DeckId::Me], None);
    round(&mut e, &[1]);
    let mut json = serde_json::to_value(e.save()).unwrap();
    json["game"]["turn"] = 42.into();
    json["decks"] = serde_json::json!([]);
    let e = Engine::seeded(serde_json::from_value(json).unwrap(), 1);
    let view = e.view();
    assert!(view.game.is_none());
    assert!(view.decks.iter().all(|d| d.enabled));
}
