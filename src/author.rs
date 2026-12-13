//! Strict JSON authoring subset for tools. Source text is never interpreted as XML.
use crate::*;
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Brief {
    pub title: String,
    pub lang: String,
    pub author: Option<String>,
    pub source: Option<String>,
    pub roles: Vec<Speaker>,
    #[schemars(length(min = 1))]
    pub chapters: Vec<Part>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Speaker {
    id: String,
    name: String,
    lang: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Part {
    id: String,
    title: String,
    #[schemars(length(min = 1))]
    blocks: Vec<Cue>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Cue {
    Say {
        id: String,
        role: String,
        text: String,
        lang: Option<String>,
        style: Option<String>,
        emotion: Option<String>,
        blend: Option<String>,
        #[schemars(range(min = 0, max = 1))]
        intensity: Option<f64>,
        #[schemars(range(min = 0.5, max = 2.0))]
        rate: Option<f64>,
        #[schemars(range(min = -6.0, max = 6.0))]
        pitch: Option<f64>,
        #[schemars(range(min = -12.0, max = 6.0))]
        gain: Option<f64>,
    },
    Figure {
        id: String,
        href: String,
        #[schemars(length(min = 1))]
        alt: String,
        caption: Option<String>,
        align: Option<String>,
        #[schemars(range(min = 1, max = 100))]
        width: Option<u8>,
    },
    Direction {
        id: String,
        text: String,
    },
    Heading {
        id: String,
        text: String,
        speak: bool,
        lang: Option<String>,
    },
    Pause {
        #[schemars(range(min = 0, max = 30000))]
        ms: i64,
    },
}

impl From<Cue> for Block {
    fn from(c: Cue) -> Self {
        let pos = Pos::default();
        match c {
            Cue::Say {
                id,
                role,
                text,
                lang,
                style,
                emotion,
                blend,
                intensity,
                rate,
                pitch,
                gain,
            } => Block::Say(Say {
                id,
                role,
                lang,
                params: Params {
                    style,
                    emotion,
                    blend,
                    intensity,
                    rate,
                    pitch,
                    gain,
                },
                content: vec![Inline::Text(text)],
                src: None,
                pos,
            }),
            Cue::Figure {
                id,
                href,
                alt,
                caption,
                align,
                width,
            } => Block::Figure(Figure {
                id,
                href,
                alt,
                caption,
                align,
                width,
                pos,
            }),
            Cue::Direction { id, text } => Block::Direction(Direction {
                id,
                text,
                src: None,
                pos,
            }),
            Cue::Heading {
                id,
                text,
                speak,
                lang,
            } => Block::Heading(Heading {
                id,
                speak,
                role: None,
                lang,
                params: Params::default(),
                content: vec![Inline::Text(text)],
                src: None,
                pos,
            }),
            Cue::Pause { ms } => Block::Pause(Pause { ms, pos }),
        }
    }
}

impl Brief {
    /// Build the document and re-parse the serialized XML before returning it.
    pub fn compile(self) -> Result<String, Vec<Diagnostic>> {
        let pos = Pos::default();
        if self.chapters.is_empty() || self.chapters.iter().any(|c| c.blocks.is_empty()) {
            return Err(vec![Diagnostic::new(ErrorCode::EmptyContent, pos)]);
        }
        let doc = Document {
            legacy: LegacySource::default(),
            lang: self.lang,
            meta: Meta {
                title: self.title,
                author: self.author,
                source: self.source,
                pos,
            },
            roles: self
                .roles
                .into_iter()
                .map(|s| Role {
                    id: s.id,
                    name: s.name,
                    description: None,
                    default_style: None,
                    lang: s.lang,
                    pos,
                })
                .collect(),
            styles: vec![],
            chapters: self
                .chapters
                .into_iter()
                .map(|c| Chapter {
                    id: c.id,
                    title: c.title,
                    style: None,
                    blocks: c.blocks.into_iter().map(Block::from).collect(),
                    pos,
                })
                .collect(),
            pos,
        };
        let xml = write(&doc);
        let normalized = parse_bytes(xml.as_bytes())?;
        Ok(write(&normalized))
    }
}

/// Supply the same closed vocabulary to constrained generators and validators.
pub fn input_schema() -> serde_json::Value {
    with_vocabulary(schemars::schema_for!(Brief).as_value().clone())
}

fn with_vocabulary(mut schema: serde_json::Value) -> serde_json::Value {
    let variants = schema["$defs"]["Cue"]["oneOf"]
        .as_array_mut()
        .expect("tagged cues");
    let figure = variants
        .iter_mut()
        .find(|v| v["properties"]["kind"]["const"] == "figure")
        .expect("figure cue");
    figure["properties"]["align"]["enum"] = serde_json::json!(["left", "center", "right", null]);
    figure["properties"]["href"]["pattern"] = serde_json::json!(crate::schema::IMAGE_PATH);
    let say = variants
        .iter_mut()
        .find(|v| v["properties"]["kind"]["const"] == "say")
        .expect("say cue");
    let mut emotions = serde_json::json!(emotion::EMOTIONS);
    emotions
        .as_array_mut()
        .unwrap()
        .push(serde_json::Value::Null);
    for key in ["emotion", "blend"] {
        say["properties"][key]["enum"] = emotions.clone();
    }
    let mut styles = standard_styles()
        .iter()
        .map(|s| Some(s.id))
        .collect::<Vec<_>>();
    styles.push(None);
    say["properties"]["style"]["enum"] = serde_json::json!(styles);
    schema
}

/// Array order is the authoring order. The XML writer derives next attributes.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListBrief {
    title: String,
    #[schemars(length(min = 1, max = 4096))]
    items: Vec<ListItem>,
}
#[derive(Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum ListItem {
    File { id: String, href: String },
    Book { id: String, book: Brief },
    List { id: String, list: ListBrief },
}
impl ListBrief {
    fn build(self, depth: usize) -> Result<list::Work, Vec<Diagnostic>> {
        use list::{Entry, List, Target, Work};
        let pos = Pos::default();
        if depth >= list::MAX_LIST_DEPTH || self.items.len() > list::MAX_ENTRIES {
            return Err(vec![Diagnostic::new(ErrorCode::ListLimit, pos)]);
        }
        let mut entries = Vec::new();
        for item in self.items {
            let (id, target) = match item {
                ListItem::File { id, href } => (id, Target::File(href)),
                ListItem::Book { id, book } => {
                    (id, Target::Inline(parse_work(book.compile()?.as_bytes())?))
                }
                ListItem::List { id, list } => (id, Target::Inline(list.build(depth + 1)?)),
            };
            entries.push(Entry { id, target, pos });
        }
        Ok(Work::List(List {
            title: self.title,
            entries,
        }))
    }
    pub fn compile(self) -> Result<String, Vec<Diagnostic>> {
        let xml = self.build(0)?.to_xml();
        parse_work(xml.as_bytes())?;
        Ok(xml)
    }
}
pub fn list_schema() -> serde_json::Value {
    with_vocabulary(schemars::schema_for!(ListBrief).as_value().clone())
}
