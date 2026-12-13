//! Reading view for a validated ONML document. No voice assignments or engine cues.
use crate::{
    ast::*,
    write::{escape_attr, escape_text},
};
use std::collections::HashMap;

/// Render a standalone XHTML reading view, retaining segment ids for alignment.
pub fn to_xhtml(doc: &Document) -> String {
    let roles: HashMap<_, _> = doc
        .roles
        .iter()
        .map(|r| (r.id.as_str(), (r.name.as_str(), r.lang.as_deref())))
        .collect();
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"",
    );
    escape_attr(&doc.lang, &mut out);
    out.push_str("\"><head><title>");
    escape_text(&doc.meta.title, &mut out);
    out.push_str("</title></head><body>\n");
    for chapter in &doc.chapters {
        open("section", &chapter.id, None, &mut out);
        heading("h1", &chapter.title, &mut out);
        blocks(&chapter.blocks, &doc.lang, &roles, &mut out);
        out.push_str("</section>\n");
    }
    out.push_str("</body></html>\n");
    out
}

fn open(tag: &str, id: &str, lang: Option<&str>, out: &mut String) {
    out.push('<');
    out.push_str(tag);
    out.push_str(" id=\"");
    escape_attr(id, out);
    out.push('"');
    if let Some(lang) = lang {
        out.push_str(" xml:lang=\"");
        escape_attr(lang, out);
        out.push('"');
    }
    out.push('>');
}

fn heading(tag: &str, text: &str, out: &mut String) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
    escape_text(text, out);
    out.push_str("</");
    out.push_str(tag);
    out.push_str(">\n");
}

fn blocks(
    items: &[Block],
    doc_lang: &str,
    roles: &HashMap<&str, (&str, Option<&str>)>,
    out: &mut String,
) {
    for item in items {
        match item {
            Block::Scene(s) => {
                open("section", &s.id, None, out);
                if let Some(title) = &s.title {
                    heading("h2", title, out);
                }
                blocks(&s.blocks, doc_lang, roles, out);
                out.push_str("</section>\n");
            }
            Block::Heading(h) => {
                let role_lang = roles
                    .get(h.role.as_deref().unwrap_or("narrator"))
                    .and_then(|(_, l)| *l);
                let lang = h.lang.as_deref().or(role_lang).filter(|l| *l != doc_lang);
                open("h3", &h.id, lang, out);
                inline(&h.content, out);
                out.push_str("</h3>\n");
            }
            Block::Say(s) => {
                let role = roles.get(s.role.as_str());
                let lang = s
                    .lang
                    .as_deref()
                    .or_else(|| role.and_then(|(_, l)| *l))
                    .filter(|l| *l != doc_lang);
                open("p", &s.id, lang, out);
                if s.role != "narrator" {
                    let display = role.map_or(s.role.as_str(), |(n, _)| *n);
                    out.push_str("<strong>");
                    escape_text(display, out);
                    out.push_str("</strong><br/>");
                }
                inline(&s.content, out);
                out.push_str("</p>\n");
            }
            Block::Figure(f) => {
                let margin = match f.align.as_deref() {
                    Some("left") => "1em auto 1em 0",
                    Some("right") => "1em 0 1em auto",
                    _ => "1em auto",
                };
                out.push_str(r#"<figure id=""#);
                escape_attr(&f.id, out);
                out.push_str(&format!(
                    r#"" style="width:{}%;margin:{margin};break-inside:avoid"><img src=""#,
                    f.width.unwrap_or(100)
                ));
                escape_attr(&f.href.replace(' ', "%20"), out);
                out.push_str(r#"" alt=""#);
                escape_attr(&f.alt, out);
                out.push_str(r#"" style="display:block;width:100%;height:auto"/>"#);
                if let Some(text) = &f.caption {
                    heading("figcaption", text, out);
                }
                out.push_str("</figure>\n");
            }
            Block::Direction(d) => {
                open("p", &d.id, None, out);
                out.push_str("<i>");
                escape_text(&d.text, out);
                out.push_str("</i></p>\n");
            }
            Block::Skip(s) => {
                open("p", &s.id, None, out);
                escape_text(&s.text, out);
                out.push_str("</p>\n");
            }
            Block::Pause(_) => {}
        }
    }
}

fn inline(items: &[Inline], out: &mut String) {
    for item in items {
        match item {
            Inline::Text(t) => escape_text(t, out),
            Inline::Pronounce(p) => escape_text(&p.text, out),
            Inline::Pause(_) => {}
            Inline::Verse(v) => {
                out.push_str("<span style=\"white-space: pre-line\">");
                inline(&v.content, out);
                out.push_str("</span>");
            }
            Inline::Em(e) => {
                let tags = match e.level {
                    EmLevel::Strong => ("<strong>", "</strong>"),
                    EmLevel::Moderate => ("<em>", "</em>"),
                    EmLevel::Reduced | EmLevel::None => ("", ""),
                };
                out.push_str(tags.0);
                inline(&e.content, out);
                out.push_str(tags.1);
            }
            Inline::Span(s) => {
                out.push_str("<span xml:lang=\"");
                escape_attr(&s.lang, out);
                out.push_str("\">");
                inline(&s.content, out);
                out.push_str("</span>");
            }
        }
    }
}
