use jumpcut::{
    Attributes, Element, ElementText::Styled, Metadata, Screenplay, blank_attributes, p, parse,
    parse_fdx, tr,
};
use pretty_assertions::assert_eq;

#[test]
fn fountain_output_round_trips_metadata_and_core_body_elements() {
    let mut metadata = Metadata::new();
    metadata.insert(
        "title".into(),
        vec![
            Styled(vec![tr("BRICK & STEEL", vec!["Bold", "Underline"])]),
            "FULL RETIRED".into(),
        ],
    );
    metadata.insert("credit".into(), vec!["Written by".into()]);
    metadata.insert("author".into(), vec!["Stu Maschwitz".into()]);
    metadata.insert("fmt".into(), vec!["balanced allow-lowercase-title".into()]);

    let screenplay = Screenplay {
        metadata,
        imported_layout: None,
        imported_title_page: None,
        elements: vec![
            Element::SceneHeading(
                p("INT. HOUSE - DAY"),
                Attributes {
                    scene_number: Some("12".into()),
                    ..Default::default()
                },
            ),
            Element::Action(p("John enters."), blank_attributes()),
            Element::DialogueBlock(vec![
                Element::Character(p("BRICK"), blank_attributes()),
                Element::Parenthetical(p("(quietly)"), blank_attributes()),
                Element::Dialogue(
                    Styled(vec![tr("Hello", vec!["Italic"]), tr(".", vec![])]),
                    blank_attributes(),
                ),
            ]),
            Element::Transition(p("CUT TO:"), blank_attributes()),
        ],
    };

    let rendered = screenplay.to_fountain();
    let reparsed = parse(&rendered);

    assert_eq!(reparsed.elements, screenplay.elements);
    assert_eq!(
        reparsed.metadata.get("title"),
        Some(&vec!["BRICK & STEEL".into(), "FULL RETIRED".into()])
    );
    for key in ["credit", "author", "fmt"] {
        assert_eq!(reparsed.metadata.get(key), screenplay.metadata.get(key));
    }
}

#[test]
fn fountain_output_forces_ambiguous_elements_to_preserve_type() {
    let screenplay = Screenplay {
        metadata: Metadata::new(),
        imported_layout: None,
        imported_title_page: None,
        elements: vec![
            Element::SceneHeading(p("inside the school bus"), blank_attributes()),
            Element::Action(p("INT. HOUSE - DAY"), blank_attributes()),
            Element::DialogueBlock(vec![
                Element::Character(p("McGregor"), blank_attributes()),
                Element::Dialogue(p("What the fuck!?"), blank_attributes()),
            ]),
            Element::Transition(p("Fade to black."), blank_attributes()),
        ],
    };

    let rendered = screenplay.to_fountain();

    assert!(rendered.contains(".inside the school bus"));
    assert!(rendered.contains("!INT. HOUSE - DAY"));
    assert!(rendered.contains("@McGregor"));
    assert!(rendered.contains("> Fade to black."));
    assert_eq!(parse(&rendered).elements, screenplay.elements);
}

#[test]
fn fountain_output_round_trips_dual_dialogue_page_breaks_and_centered_markers() {
    let screenplay = Screenplay {
        metadata: Metadata::new(),
        imported_layout: None,
        imported_title_page: None,
        elements: vec![
            Element::Action(
                p("THE END"),
                Attributes {
                    centered: true,
                    ..Default::default()
                },
            ),
            Element::DualDialogueBlock(vec![
                Element::DialogueBlock(vec![
                    Element::Character(p("BRICK"), blank_attributes()),
                    Element::Dialogue(p("Left side."), blank_attributes()),
                ]),
                Element::DialogueBlock(vec![
                    Element::Character(p("STEEL"), blank_attributes()),
                    Element::Dialogue(p("Right side."), blank_attributes()),
                ]),
            ]),
            Element::Action(
                p("New page action."),
                Attributes {
                    starts_new_page: true,
                    ..Default::default()
                },
            ),
        ],
    };

    let rendered = screenplay.to_fountain();

    assert!(rendered.contains("> THE END <"));
    assert!(rendered.contains("STEEL ^"));
    assert!(rendered.contains("===\n\nNew page action."));
    assert_eq!(parse(&rendered).elements, screenplay.elements);
}

#[test]
fn imported_fdx_can_be_emitted_as_fountain() {
    let xml = std::fs::read_to_string("tests/fixtures/fdx-import/brick-n-steel-basic.fdx")
        .expect("fixture should load");

    let screenplay = parse_fdx(&xml).expect("fdx should parse");
    let fountain = screenplay.to_fountain();
    let reparsed = parse(&fountain);

    assert_eq!(
        reparsed.metadata.get("title"),
        screenplay.metadata.get("title")
    );
    assert_eq!(reparsed.elements, screenplay.elements);
}

#[test]
fn fountain_to_fdx_to_fountain_probe_surfaces_current_lossy_title_page_edge() {
    let source = r#"Title:
    _**BRICK & STEEL**_
    FULL RETIRED
Credit: Written by
Author: Stu Maschwitz
Fmt: balanced allow-lowercase-title

.inside the school bus #12#

!INT. HOUSE - DAY

@McGregor
(quietly)
*Hello*.

BRICK
Left side.

STEEL ^
Right side.

===

> ACT ONE <

~Sing me a song
~of sixpence

> Fade to black.
"#;

    let original = parse(source);
    let mut fdx_source = parse(source);
    let fdx = fdx_source.to_fdx();
    let from_fdx = parse_fdx(&fdx).expect("generated fdx should parse");
    let fountain = from_fdx.to_fountain();
    let reparsed = parse(&fountain);

    assert_eq!(reparsed.elements, original.elements);
    assert_ne!(
        reparsed.metadata.get("title"),
        original.metadata.get("title")
    );
    assert_ne!(reparsed.metadata, original.metadata);
}

#[test]
fn fountain_output_drops_legacy_frontmatter_metadata_key() {
    let mut metadata = Metadata::new();
    metadata.insert("title".into(), vec!["MY SCREENPLAY".into()]);
    metadata.insert("frontmatter".into(), vec!["legacy".into()]);

    let screenplay = Screenplay {
        metadata,
        imported_layout: None,
        imported_title_page: None,
        elements: vec![Element::Action(p("Body."), blank_attributes())],
    };

    let rendered = screenplay.to_fountain();
    let reparsed = parse(&rendered);

    assert!(!rendered.contains("Frontmatter:"));
    assert!(!reparsed.metadata.contains_key("frontmatter"));
}

#[test]
fn imported_fdx_title_overflow_pages_export_as_frontmatter_count_and_body_content() {
    let xml = std::fs::read_to_string("tests/fixtures/fdx-import/title-pages-multi.fdx")
        .expect("fixture should load");

    let screenplay = parse_fdx(&xml).expect("fdx should parse");
    let fountain = screenplay.to_fountain();
    let reparsed = parse(&fountain);

    assert!(fountain.contains("Frontmatter-page-count: 1"));
    assert!(!fountain.contains("Frontmatter:"));
    assert!(fountain.contains("WRITERS' NOTE"));
    assert_eq!(
        reparsed.metadata.get("frontmatter-page-count"),
        Some(&vec!["1".into()])
    );
    assert!(matches!(
        reparsed
            .elements
            .first()
            .expect("expected first frontmatter element"),
        Element::Action(_, _)
    ));
}

#[test]
fn imported_fdx_title_overflow_pages_normalize_tabs_before_fountain_export() {
    let xml = std::fs::read_to_string("tests/fixtures/fdx-import/title-page-cast-page.fdx")
        .expect("fixture should load");

    let screenplay = parse_fdx(&xml).expect("fdx should parse");
    let fountain = screenplay.to_fountain();

    assert!(fountain.contains("Frontmatter-page-count: 1"));
    assert!(!fountain.contains('\t'));
    assert!(fountain.contains("**ALAN**"));
    assert!(fountain.contains("Late 30s, anxious unemployed stay-at-home dad."));
}

#[test]
fn forced_numeric_cues_round_trip_with_uppercase_extensions() {
    let screenplay = parse("@23 (QUIETLY)\nHello.");
    let rendered = screenplay.to_fountain();
    assert!(rendered.contains("@23 (QUIETLY)"));
    assert_eq!(parse(&rendered).elements, screenplay.elements);
}
