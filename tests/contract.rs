use onml::{emotion::*, *};
use std::process::Command;

const DIALOG: &str = include_str!("../site/public/schema/1.0/dialog.onml");
const DIR: &str = "site/public/schema/1.0";

#[test]
fn same_words_different_views() {
    let doc = parse(DIALOG).unwrap();
    let page = to_xhtml(&doc);
    let speech = to_ssml(&doc).ssml;
    for visible in ["Am Kai", "Sie senkt die Stimme.", "Mira", "Jan"] {
        assert!(page.contains(visible));
        assert!(!speech.contains(visible));
    }
    assert!(speech.contains("450ms") && !page.contains("450ms"));
    assert!(speech.contains("Hörst du das?") && page.contains("Hörst du das?"));
    assert_eq!(parse(&write(&doc)).unwrap(), doc);
    assert_eq!(
        resolve_document(&doc)[1].resolved.emotion.as_deref(),
        Some("fear.worry.dread")
    );
}

#[test]
fn hierarchy_is_closed_and_symmetric() {
    for a in EMOTIONS {
        if let Some((parent, _)) = a.rsplit_once('.') {
            assert!(EMOTIONS.contains(&parent));
        }
        assert!(!compatible(a, a));
        for b in EMOTIONS {
            assert_eq!(compatible(a, b), compatible(b, a));
        }
    }
    assert!(compatible("joy.relief", "sadness.longing"));
    assert!(compatible("joy.relief", "fear.worry.dread"));
    assert!(compatible("sadness.grief", "calm.serenity"));
    assert!(compatible("affection", "surprise.wonder"));
    assert!(!compatible("joy.delight.elation", "sadness.grief.despair"));
    assert!(!compatible("fear", "fear.worry"));
    assert!(!compatible("neutral", "anger"));
}

#[test]
fn invalid_author_intent_cannot_be_repaired_by_fallback() {
    for (replacement, expected) in [
        ("blend=\"joy\"", ErrorCode::MissingEmotion),
        ("emotion=\"fear.delight\"", ErrorCode::UnknownEmotion),
        (
            "emotion=\"fear\" blend=\"calm\"",
            ErrorCode::EmotionConflict,
        ),
    ] {
        let bad = DIALOG.replace(
            "emotion=\"fear.worry.dread\" blend=\"affection\"",
            replacement,
        );
        let err = &parse(&bad).unwrap_err()[0];
        assert_eq!(err.code, expected);
        assert_eq!(err.element_id.as_deref(), Some("s2"));
    }
}

#[test]
fn supported_parent_and_pair_win() {
    let caps = Capabilities {
        model: "fake".into(),
        emotions: ["fear", "fear.worry", "affection"]
            .map(String::from)
            .to_vec(),
        blends: vec![["fear.worry".into(), "affection".into()]],
    };
    assert!(caps.validate());
    assert_eq!(
        caps.select("fear.worry.dread", Some("affection.trust")),
        (Some("fear.worry"), Some("affection"))
    );
    assert_eq!(caps.select("joy", Some("affection")), (None, None));
}

#[test]
fn both_planning_modes_report_loss() {
    for strict in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_onml"));
        cmd.arg("plan");
        if strict {
            cmd.arg("--strict");
        }
        let result = cmd
            .args([format!("{DIR}/model.json"), format!("{DIR}/dialog.onml")])
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(i32::from(strict)));
        let plan: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(plan["accepted"], !strict);
        assert_eq!(
            plan["segments"][1]["selected"],
            serde_json::json!(["fear", null])
        );
    }
}

#[test]
fn generated_examples_are_checked_and_escaped() {
    for stem in ["dialog", "video", "audiobook"] {
        let raw = std::fs::read_to_string(format!("{DIR}/{stem}.json")).unwrap();
        let compile = |s: &str| serde_json::from_str::<author::Brief>(s).unwrap().compile();
        assert_eq!(
            compile(&raw).unwrap(),
            std::fs::read_to_string(format!("{DIR}/{stem}.onml")).unwrap()
        );
        assert!(compile(&raw.replace("\"id\":\"narrator\"", "\"id\":\"other\"")).is_err());
    }
    let raw = include_str!("../site/public/schema/1.0/dialog.json");
    let brief: author::Brief =
        serde_json::from_str(&raw.replace("Hörst du das?", "A & B <pause/>")).unwrap();
    let xml = brief.compile().unwrap();
    assert!(xml.contains("A &amp; B &lt;pause/&gt;"));
    assert!(!to_xhtml(&parse(&xml).unwrap()).contains("<pause/>"));
}

#[test]
fn ai_vocabulary_matches_validator() {
    let schema = author::input_schema();
    let variants = schema["$defs"]["Cue"]["oneOf"].as_array().unwrap();
    let say = variants
        .iter()
        .find(|v| v["properties"]["kind"]["const"] == "say")
        .unwrap();
    for key in ["emotion", "blend"] {
        let allowed = say["properties"][key]["enum"].as_array().unwrap();
        assert_eq!(allowed.len(), EMOTIONS.len() + 1);
        assert!(EMOTIONS.iter().all(|v| allowed.iter().any(|a| a == v)));
    }
}

#[test]
fn cli_ssml_json_and_version() {
    let out = Command::new(env!("CARGO_BIN_EXE_onml"))
        .args(["ssml", "--json", &format!("{DIR}/dialog.onml")])
        .output()
        .unwrap();
    assert!(out.status.success());
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(val["ssml"].as_str().unwrap().contains("<speak"));
    assert!(!val["report"].as_array().unwrap().is_empty());

    let ver = Command::new(env!("CARGO_BIN_EXE_onml"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(ver.status.success());
    assert!(String::from_utf8(ver.stdout).unwrap().starts_with("onml "));
}
