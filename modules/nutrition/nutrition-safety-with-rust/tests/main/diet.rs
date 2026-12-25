use nutrition_safety::diet::{Allergies, ByMouth, Food, Order, Serve, check};

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

/// Allergic to alpha, avoids beta, eats soft food.
fn order() -> Order {
    Order {
        by_mouth: ByMouth::Textures(names(&["Soft", "smooth"])),
        allergies: Allergies::Known(names(&["Alpha"])),
        avoid: names(&["beta"]),
    }
}

fn food(contains: &[&str]) -> Food {
    Food {
        texture: Some(" soft ".into()),
        contains: Some(names(contains)),
    }
}

fn refused(s: &Serve) -> bool {
    matches!(s, Serve::DoNotServe { reasons } if reasons.len() == 1)
}

fn unknown(s: &Serve) -> bool {
    matches!(s, Serve::Unknown { reasons } if reasons.len() == 1)
}

fn with(edit: impl Fn(&mut Order)) -> Serve {
    let mut o = order();
    edit(&mut o);
    check(&o, &food(&["gamma"]))
}

#[test]
fn food_that_fits_the_order_may_be_served() {
    assert_eq!(check(&order(), &food(&["gamma"])), Serve::MayServe);
    assert_eq!(check(&order(), &food(&[])), Serve::MayServe);
}

#[test]
fn an_allergen_or_something_to_avoid_rules_it_out_whatever_the_case() {
    assert!(refused(&check(&order(), &food(&["gamma", " ALPHA "]))));
    assert!(refused(&check(&order(), &food(&["Beta"]))));
}

#[test]
fn nothing_by_mouth_rules_out_all_food() {
    assert!(refused(&with(|o| o.by_mouth = ByMouth::Nothing)));
}

#[test]
fn no_order_is_unknown_never_eats_anything() {
    assert!(unknown(&with(|o| o.by_mouth = ByMouth::NotRecorded)));
    assert!(unknown(&with(|o| o.by_mouth = ByMouth::Textures(vec![]))));
    assert!(unknown(&with(|o| {
        o.by_mouth = ByMouth::Textures(names(&["soft", ""]));
    })));
}

#[test]
fn a_texture_not_allowed_is_ruled_out_and_one_not_recorded_is_unknown() {
    let mut f = food(&[]);
    f.texture = Some("hard".into());
    assert!(refused(&check(&order(), &f)));
    for none in [None, Some(" ".to_string())] {
        f.texture = none;
        assert!(unknown(&check(&order(), &f)));
    }
}

#[test]
fn allergies_nobody_asked_about_are_unknown_never_none() {
    assert!(unknown(&with(|o| o.allergies = Allergies::NotAsked)));
    assert!(unknown(&with(|o| o.allergies = Allergies::Known(vec![]))));
    assert!(unknown(&with(|o| {
        o.allergies = Allergies::Known(names(&["alpha", " "]));
    })));
    assert!(unknown(&with(|o| o.avoid = names(&[""]))));
    assert_eq!(
        with(|o| o.allergies = Allergies::NoneKnown),
        Serve::MayServe
    );
}

#[test]
fn food_with_undeclared_ingredients_is_unknown_when_anything_is_excluded() {
    let mut f = food(&[]);
    f.contains = None;
    assert!(unknown(&check(&order(), &f)));
    assert!(unknown(&check(&order(), &food(&["gamma", " "]))));
    let open = Order {
        allergies: Allergies::NoneKnown,
        avoid: vec![],
        ..order()
    };
    assert_eq!(check(&open, &f), Serve::MayServe);
}

#[test]
fn a_reason_to_refuse_shows_whatever_is_missing() {
    let mut o = order();
    o.by_mouth = ByMouth::NotRecorded;
    assert!(refused(&check(&o, &food(&["alpha"]))));
}

#[test]
fn a_word_for_no_name_is_a_blank_and_never_served() {
    for word in ["unknown", "N/A", "Not known", "?"] {
        assert!(unknown(&with(
            |o| o.allergies = Allergies::Known(names(&[word]))
        )));
        assert!(unknown(&with(|o| o.avoid = names(&["beta", word]))));
        assert!(unknown(&check(&order(), &food(&["gamma", word]))));
        // The order and the food both say so: that is no texture that was allowed.
        let mut o = order();
        o.by_mouth = ByMouth::Textures(names(&[word]));
        let mut f = food(&["gamma"]);
        f.texture = Some(word.into());
        assert!(unknown(&check(&o, &f)), "{word}");
        assert!(unknown(&check(&order(), &f)), "{word}");
    }
}
