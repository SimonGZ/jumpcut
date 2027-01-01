use jumpcut::{Element, blank_attributes, p, parse};
use pretty_assertions::assert_eq;

#[test]
fn it_handles_basic_dual_dialogue() {
    let text = "BRICK\nScrew retirement.\n\nSTEEL ^\nScrew retirement.";
    let expected = vec![Element::DualDialogueBlock(vec![
        Element::DialogueBlock(vec![
            Element::Character(p("BRICK"), blank_attributes()),
            Element::Dialogue(p("Screw retirement."), blank_attributes()),
        ]),
        Element::DialogueBlock(vec![
            Element::Character(p("STEEL"), blank_attributes()),
            Element::Dialogue(p("Screw retirement."), blank_attributes()),
        ]),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle basic dual dialogue"
    );
}

#[test]
fn it_handles_dual_dialogue_with_lowercase_character_extension() {
    let text = "CASEY\nHello.\n\nMORGAN (quietly) ^\nHi.";
    let expected = vec![Element::DualDialogueBlock(vec![
        Element::DialogueBlock(vec![
            Element::Character(p("CASEY"), blank_attributes()),
            Element::Dialogue(p("Hello."), blank_attributes()),
        ]),
        Element::DialogueBlock(vec![
            Element::Character(p("MORGAN (quietly)"), blank_attributes()),
            Element::Dialogue(p("Hi."), blank_attributes()),
        ]),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle dual dialogue with a lowercase character extension"
    );
}
