use onml::{
    ErrorCode as Code,
    list::{Work, resolve},
    parse_work,
};
use std::{fs, path::Path, process::Command};

fn list(items: &str) -> String {
    format!(r#"<list xmlns="urn:opennarration:onml:1" version="1.0" title="Test">{items}</list>"#)
}
fn link(id: &str, path: &str) -> String {
    format!(r#"<item id="{id}" href="{path}"/>"#)
}
#[test]
fn order_and_reorder() {
    let xml = list(r#"<item id="b" href="b.onml"/><item id="a" next="b" href="a.onml"/>"#);
    let mut work = parse_work(xml.as_bytes()).unwrap();
    let sorted = work.to_xml();
    assert_eq!(parse_work(sorted.as_bytes()).unwrap().to_xml(), sorted);
    let Work::List(l) = &mut work else { panic!() };
    assert_eq!(l.entries[0].id, "a");
    l.entries.swap(0, 1);
    let reordered = work.to_xml();
    assert!(reordered.contains(r#"id="b" next="a""#));
    assert_eq!(
        parse_work(reordered.as_bytes()).unwrap().to_xml(),
        reordered
    );
}
#[test]
fn broken_chains() {
    for (items, code) in [
        ("", Code::EmptyContent),
        (r#"<item id="a" href="a.onml" next="a"/>"#, Code::OrderCycle),
        (
            r#"<item id="a" href="a.onml" next="b"/>"#,
            Code::UnknownNext,
        ),
        (
            r#"<item id="a" href="a.onml"/><item id="a" href="b.onml"/>"#,
            Code::DuplicateId,
        ),
        (
            r#"<item id="a" href="a.onml"/><item id="b" href="b.onml"/>"#,
            Code::Disconnected,
        ),
        (
            r#"<item id="a" href="a.onml"/><item id="b" href="b.onml" next="c"/><item id="c" href="c.onml" next="b"/>"#,
            Code::OrderCycle,
        ),
        (
            r#"<item id="a" href="a.onml" next="c"/><item id="b" href="b.onml" next="c"/><item id="c" href="c.onml"/>"#,
            Code::MultiplePrevious,
        ),
    ] {
        assert_eq!(
            parse_work(list(items).as_bytes()).unwrap_err()[0].code,
            code
        );
    }
    assert_eq!(
        parse_work(
            br#"<list xmlns="urn:opennarration:onml:1" title="T"><item id="a" href="a.onml"/></list>"#
        )
        .unwrap_err()[0]
            .code,
        Code::MissingAttribute
    );
    assert_eq!(
        parse_work(
            br#"<list xmlns="urn:opennarration:onml:1" version="2.0" title="T"><item id="a" href="a.onml"/></list>"#
        )
        .unwrap_err()[0]
            .code,
        Code::UnsupportedVersion
    );
}
#[test]
fn local_ids_and_exclusive_targets() {
    let nested = list(&link("a", "Kapitel 1/a.onml"));
    let item = format!(r#"<item id="a">{nested}</item>"#);
    parse_work(list(&item).as_bytes()).unwrap();
    for bad in [
        r#"<item id="a"/>"#.into(),
        r#"<item id="a" prev="b" href="a.onml"/>"#.into(),
        format!(r#"<item id="x" next="a">{nested}</item>"#),
        format!(r#"<item id="a" href="a.onml">{nested}</item>"#),
        format!(r#"<item id="a">{nested}{nested}</item>"#),
        r#"<item id="a"><book version="1.0" lang="de"/></item>"#.into(),
    ] {
        assert!(parse_work(list(&bad).as_bytes()).is_err(), "{bad}");
    }
    for path in [
        "/a.onml",
        "https://host/a.onml",
        "a//b.onml",
        "a.xml",
        "a%20b.onml",
        ".onml",
    ] {
        assert!(parse_work(list(&link("a", path)).as_bytes()).is_err());
    }
}
#[test]
fn project_boundary_cycles_and_reuse() {
    let dir = std::env::temp_dir().join(format!("onml-lists-{}", std::process::id()));
    let root = dir.join("project");
    fs::create_dir(&dir).unwrap();
    fs::create_dir(&root).unwrap();
    let file = root.join("root.onml");
    let other = root.join("other.onml");
    fs::write(&file, list(&link("self", "./root.onml"))).unwrap();
    assert_eq!(
        resolve(&file).unwrap_err().diagnostics[0].code,
        Code::FileCycle
    );
    fs::write(&file, list(&link("a", "other.onml"))).unwrap();
    assert_eq!(
        resolve(&file).unwrap_err().diagnostics[0].code,
        Code::FileUnavailable
    );
    fs::write(&other, list(&link("b", "./root.onml"))).unwrap();
    let err = resolve(&file).unwrap_err();
    assert_eq!(err.path, ["a", "b"]);
    assert_eq!(err.diagnostics[0].code, Code::FileCycle);
    fs::write(&other, list(&link("b", "../outside.onml"))).unwrap();
    fs::write(dir.join("outside.onml"), "").unwrap();
    assert_eq!(
        resolve(&file).unwrap_err().diagnostics[0].code,
        Code::InvalidPath
    );
    fs::copy("site/public/schema/1.0/dialog.onml", &other).unwrap();
    fs::write(
        &file,
        list(r#"<item id="a" next="b" href="other.onml"/><item id="b" href="./other.onml"/>"#),
    )
    .unwrap();
    assert_eq!(
        resolve(&file).unwrap().to_xml().matches("<book ").count(),
        2
    );
    fs::rename(&other, root.join("dialog.onml")).unwrap();
    fs::write(&other, list(&link("a", "dialog.onml"))).unwrap();
    let shared = resolve(&file).unwrap().to_xml();
    assert_eq!(shared.matches("<list ").count(), 3);
    assert_eq!(shared.matches("<book ").count(), 2);
    assert_eq!(parse_work(shared.as_bytes()).unwrap().to_xml(), shared);
    for i in 0..17 {
        fs::write(
            root.join(format!("{i}.onml")),
            list(&link("a", &format!("{}.onml", i + 1))),
        )
        .unwrap();
    }
    assert_eq!(
        resolve(&root.join("0.onml")).unwrap_err().diagnostics[0].code,
        Code::ListLimit
    );
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn production_examples() {
    let base = Path::new("site/public/schema/1.0");
    let run = |cmd: &str, file: &str| {
        let result = Command::new(env!("CARGO_BIN_EXE_onml"))
            .arg(cmd)
            .arg(base.join(file))
            .output()
            .unwrap();
        assert!(result.status.success(), "{:?}", result.stderr);
        String::from_utf8(result.stdout).unwrap()
    };
    let bundle = run("bundle", "collection.onml");
    assert!(!bundle.contains("href="));
    assert_eq!(bundle, run("sort", "standalone.onml"));
    let order = run("order", "collection.onml");
    assert_eq!(order, run("order", "standalone.onml"));
    let mut rest = order.as_str();
    for title in ["Der Brief", "Die Ankunft", "Das letzte Boot", "Heimweg"] {
        rest = rest.split_once(title).unwrap().1;
    }
    assert_eq!(run("create-list", "parts.json"), run("sort", "parts.onml"));
}
