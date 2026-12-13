use onml::*;
fn book(attrs: &str) -> String {
    format!(
        r#"<book xmlns="urn:opennarration:onml:1" version="1.0" lang="de"><meta><title>Buch</title></meta><roles><role id="narrator" name="Erzähler"/></roles><body><chapter id="c" title="Kapitel"><scene id="scene"><say id="s" role="narrator">Vorher.</say><figure id="bild" {attrs}/><say id="t" role="narrator">Danach.</say></scene></chapter></body></book>"#
    )
}
#[test]
fn figure_views() {
    let d = parse(&book(
        r#"href="art/cat.png" alt="Maus &amp; Katze" caption="A &lt; B" align="right" width="45""#,
    ))
    .unwrap();
    let xml = write(&d);
    assert_eq!(xml, write(&parse(&xml).unwrap()));
    let html = to_xhtml(&d);
    assert!(html.contains(r#"width:45%;margin:1em 0 1em auto"#));
    assert!(html.contains(r#"src="art/cat.png" alt="Maus &amp; Katze""#));
    assert!(html.contains("<figcaption>A &lt; B</figcaption>"));
    let audio = to_ssml(&d);
    assert!(!audio.ssml.contains("Katze") && !audio.ssml.contains("lt;"));
    assert!(audio.ssml.contains("Vorher.") && audio.ssml.contains("Danach."));
    assert!(
        audio
            .report
            .to_json()
            .to_string()
            .contains("figure_omitted")
    );
}
#[test]
fn invalid_figures() {
    for href in [
        "/a.png",
        "../a.png",
        "a/../x.png",
        "https://host/a.jpg",
        "x.html",
        "a%20b.png",
        "a.png?x",
        "a.png#x",
        "a\\b.png",
    ] {
        assert!(
            parse(&book(&format!(r#"href="{href}" alt="A""#))).is_err(),
            "{href}"
        );
    }
    for attr in [
        r#"href="a.png""#,
        r#"href="a.png" alt="  ""#,
        r#"href="a.png" alt="a" width="0""#,
        r#"href="a.png" alt="a" width="101""#,
        r#"href="a.png" alt="a" align="float""#,
    ] {
        assert!(parse(&book(attr)).is_err(), "{attr}");
    }
}
#[test]
fn rebase_linked_art() {
    use std::fs;
    let dir = std::env::temp_dir().join(format!("onml-art-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::create_dir(dir.join("Kapitel 1")).unwrap();
    let root = dir.join("index.onml");
    fs::write(&root,r#"<list xmlns="urn:opennarration:onml:1" version="1.0" title="B"><item id="first" href="Kapitel 1/book.onml"/></list>"#).unwrap();
    fs::write(
        dir.join("Kapitel 1/book.onml"),
        book(r#"href="cat.png" alt="Katze""#),
    )
    .unwrap();
    assert_eq!(
        list::resolve(&root).unwrap_err().diagnostics[0].code,
        ErrorCode::FileUnavailable
    );
    fs::write(dir.join("Kapitel 1/cat.png"), []).unwrap();
    let xml = list::resolve(&root).unwrap().to_xml();
    assert!(xml.contains("Kapitel 1/cat.png"));
    parse_work(xml.as_bytes()).unwrap();
    fs::remove_dir_all(dir).unwrap();
}
