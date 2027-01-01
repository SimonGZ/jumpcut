use jumpcut::{Element, ElementText::Styled, TextRun, blank_attributes, p, parse};
use pretty_assertions::assert_eq;
use std::collections::HashSet;

// Convenience function to make writing tests easier.
fn tr(content: &str, styles: Vec<&str>) -> TextRun {
    let mut style_strings: HashSet<String> = HashSet::new();
    for style in styles {
        style_strings.insert(style.to_string());
    }
    TextRun {
        content: content.to_string(),
        text_style: style_strings,
    }
}

#[test]
fn it_handles_basic_dialogue() {
    let text = "\nDAVID\nAnd just what does that mean?\n";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("DAVID"), blank_attributes()),
        Element::Dialogue(p("And just what does that mean?"), blank_attributes()),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle basic dialogue"
    );
}

#[test]
fn it_handles_multiple_parentheticals() {
    let text = "\nDAVID\n(prissy)\nAnd just what does that mean?\n(sniffing)\nUgh. Pooh!";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("DAVID"), blank_attributes()),
        Element::Parenthetical(p("(prissy)"), blank_attributes()),
        Element::Dialogue(p("And just what does that mean?"), blank_attributes()),
        Element::Parenthetical(p("(sniffing)"), blank_attributes()),
        Element::Dialogue(p("Ugh. Pooh!"), blank_attributes()),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle dialogue with multiple parentheticals"
    );
}

#[test]
fn it_handles_dialogue_with_line_breaks() {
    let text = "DAN\nThen let's retire them.\n_Permanently_.";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("DAN"), blank_attributes()),
        Element::Dialogue(
            Styled(vec![
                tr("Then let's retire them.\n", vec![]),
                tr("Permanently", vec!["Underline"]),
                tr(".", vec![]),
            ]),
            blank_attributes(),
        ),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle dialogue with line breaks"
    );
}

#[test]
fn it_handles_dialogue_with_multiple_line_breaks() {
    let text = "DEALER\nTen.\nFour.\nDealer gets a seven.  Hit or stand sir?\n\nMONKEY\nDude, I'm a monkey.";
    let expected = vec![
        Element::DialogueBlock(vec![
            Element::Character(p("DEALER"), blank_attributes()),
            Element::Dialogue(
                p("Ten.\nFour.\nDealer gets a seven.  Hit or stand sir?"),
                blank_attributes(),
            ),
        ]),
        Element::DialogueBlock(vec![
            Element::Character(p("MONKEY"), blank_attributes()),
            Element::Dialogue(p("Dude, I'm a monkey."), blank_attributes()),
        ]),
    ];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle forced character names"
    );
}

#[test]
fn it_handles_dialogue_with_forced_blank_lines() {
    let text = "DEALER\nTen.\nFour.\nDealer gets a seven.\n  \nHit or stand sir?";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("DEALER"), blank_attributes()),
        Element::Dialogue(
            p("Ten.\nFour.\nDealer gets a seven.\n  \nHit or stand sir?"),
            blank_attributes(),
        ),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle forced character names"
    );
}

#[test]
fn it_ignores_a_single_space_when_forcing_blank_lines() {
    let text = "DEALER\nTen.\nFour.\nDealer gets a seven.\n \nHit or stand sir?";
    let expected = vec![
        Element::DialogueBlock(vec![
            Element::Character(p("DEALER"), blank_attributes()),
            Element::Dialogue(p("Ten.\nFour.\nDealer gets a seven."), blank_attributes()),
        ]),
        Element::Action(p("Hit or stand sir?"), blank_attributes()),
    ];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should not turn a blank line with a single extraneous space into extended dialogue"
    );
}

#[test]
fn it_handles_character_extensions_in_any_case() {
    for (cue, dialogue) in [
        ("MORGAN (V.O.)", "Are you there?"),
        ("MORGAN (on the phone)", "Are you there?"),
        ("MORGAN (O.S., quietly)", "Are you there?"),
        ("MORGAN (on radio (filtered)) (quietly)", "Are you there?"),
        ("HANS (on the radio)", "What was it you said?"),
    ] {
        let text = format!("{cue}\n{dialogue}");
        let expected = vec![Element::DialogueBlock(vec![
            Element::Character(p(cue), blank_attributes()),
            Element::Dialogue(p(dialogue), blank_attributes()),
        ])];

        assert_eq!(
            parse(&text).elements,
            expected,
            "it should handle the character extension in {cue}"
        );
    }
}

#[test]
fn implicit_character_names_require_a_letter_outside_extensions() {
    for cue in ["23", "23 (QUIETLY)", "23 (quietly)", "(QUIETLY)", "..."] {
        let text = format!("{cue}\nAre you there?");
        assert_eq!(
            parse(&text).elements,
            vec![Element::Action(p(&text), blank_attributes())],
            "{cue}"
        );
    }
}

#[test]
fn it_handles_an_alphanumeric_character_name_with_an_extension() {
    let text = "R2D2 (beeping)\nAre you there?";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("R2D2 (beeping)"), blank_attributes()),
        Element::Dialogue(p("Are you there?"), blank_attributes()),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should treat a character name containing letters as a cue"
    );
}

#[test]
fn it_handles_multiple_character_extensions() {
    let text = "CASEY (V.O.) (quietly)\nAre you there?";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("CASEY (V.O.) (quietly)"), blank_attributes()),
        Element::Dialogue(p("Are you there?"), blank_attributes()),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle multiple character extensions"
    );
}

#[test]
fn it_does_not_treat_a_lowercase_name_with_an_extension_as_a_character() {
    let text = "Casey (V.O.)\nAre you there?";
    let expected = vec![Element::Action(
        p("Casey (V.O.)\nAre you there?"),
        blank_attributes(),
    )];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should not treat a lowercase character name with an extension as a cue"
    );
}

#[test]
fn it_does_not_treat_a_parenthetical_only_line_as_a_character() {
    let text = "(quietly)\nAre you there?";
    let expected = vec![Element::Action(
        p("(quietly)\nAre you there?"),
        blank_attributes(),
    )];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should not treat a parenthetical-only line as a character cue"
    );
}

#[test]
fn it_handles_forced_character_names_with_extensions() {
    let text = "@Casey (V.O.)\nAre you there?";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("Casey (V.O.)"), blank_attributes()),
        Element::Dialogue(p("Are you there?"), blank_attributes()),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle forced character names with extensions"
    );
}

#[test]
fn it_does_not_treat_action_with_parentheses_as_a_character() {
    let text = "The guard (a tall man) nods.\nHe leaves.";
    let expected = vec![Element::Action(
        p("The guard (a tall man) nods.\nHe leaves."),
        blank_attributes(),
    )];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should not treat action text containing parentheses as a character cue"
    );
}

#[test]
fn it_handles_forced_character_names() {
    let text = "\n@McGregor\nWhat the fuck!?";
    let expected = vec![Element::DialogueBlock(vec![
        Element::Character(p("McGregor"), blank_attributes()),
        Element::Dialogue(p("What the fuck!?"), blank_attributes()),
    ])];

    assert_eq!(
        parse(text).elements,
        expected,
        "it should handle forced character names"
    );
}
