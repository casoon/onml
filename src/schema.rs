// Adapted from nifelheim-onml for the standalone ONML 1.0 draft. See NOTICE.
//! Machine-readable description of ONML 1.0: standard styles, value ranges, elements and
//! error codes. The lists are the single source for validation and for generated artifacts
//! (e.g. a Typst function set); `schema_json` is their export.

use crate::{
    ast::{Alphabet, EmLevel},
    error::ErrorCode,
    json::Json,
    version,
};

/// Style used when nothing else is set.
pub const DEFAULT_STYLE: &str = "narrative";

pub const MAX_ID_LEN: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandardStyle {
    pub id: &'static str,
    /// Row in the style table (names that share a row are close relatives).
    pub group: u8,
    /// English label of the delivery or register direction.
    pub label_en: &'static str,
    /// German label of the delivery or register direction.
    pub label_de: &'static str,
    /// Only meaningful if the model supports it.
    pub needs_model_capability: bool,
}

const fn style(
    id: &'static str,
    group: u8,
    label_en: &'static str,
    label_de: &'static str,
    needs_model_capability: bool,
) -> StandardStyle {
    StandardStyle {
        id,
        group,
        label_en,
        label_de,
        needs_model_capability,
    }
}

static STANDARD_STYLES: [StandardStyle; 12] = [
    style("neutral", 1, "neutral", "neutral", false),
    style("narrative", 1, "narrative", "erzählend", false),
    style("atmospheric", 2, "atmospheric", "atmosphärisch", false),
    style("suspenseful", 2, "suspenseful", "spannungsvoll", false),
    style("thoughtful", 3, "thoughtful", "nachdenklich", false),
    style("solemn", 3, "solemn", "feierlich", false),
    style("energetic", 4, "energetic", "energisch", false),
    style("urgent", 4, "urgent", "dringlich", false),
    style("ironic", 5, "ironic", "ironisch", false),
    style("sarcastic", 5, "sarcastic", "sarkastisch", false),
    style("whispered", 6, "whispered", "flüsternd", true),
    style("shouted", 6, "shouted", "gerufen", true),
];

/// The standard styles, available without declaration.
pub fn standard_styles() -> &'static [StandardStyle] {
    &STANDARD_STYLES
}

pub fn is_standard_style(id: &str) -> bool {
    STANDARD_STYLES.iter().any(|s| s.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParamRange {
    pub name: &'static str,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub unit: &'static str,
}

impl ParamRange {
    /// `NaN` is never contained.
    pub fn contains(&self, v: f64) -> bool {
        (self.min..=self.max).contains(&v)
    }
}

pub const INTENSITY: ParamRange = ParamRange {
    name: "intensity",
    min: 0.0,
    max: 1.0,
    default: 0.5,
    unit: "",
};
pub const RATE: ParamRange = ParamRange {
    name: "rate",
    min: 0.5,
    max: 2.0,
    default: 1.0,
    unit: "x",
};
pub const PITCH: ParamRange = ParamRange {
    name: "pitch",
    min: -6.0,
    max: 6.0,
    default: 0.0,
    unit: "semitones",
};
pub const GAIN: ParamRange = ParamRange {
    name: "gain",
    min: -12.0,
    max: 6.0,
    default: 0.0,
    unit: "dB",
};
pub const PAUSE_MS_MAX: i64 = 30_000;

/// Value ranges of the numeric speech parameters.
pub fn parameter_ranges() -> &'static [ParamRange] {
    &[INTENSITY, RATE, PITCH, GAIN]
}

pub fn em_levels() -> &'static [&'static str] {
    &["none", "reduced", "moderate", "strong"]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttrSpec {
    pub name: &'static str,
    pub required: bool,
    /// `id`, `text`, `bool`, `lang`, `token`, `version`, `namespace`, `integer:pause_ms`,
    /// `number:<parameter>`, `enum:em_level`, `ref:role`, `ref:style`.
    pub kind: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElementSpec {
    pub name: &'static str,
    pub children: &'static [&'static str],
    pub attrs: &'static [AttrSpec],
    /// `elements`, `text`, `inline` (text plus inline elements) or `empty`.
    pub content: &'static str,
    /// Whether the element's text is spoken (a heading only with `speak="true"`).
    pub spoken: bool,
}

const fn a(name: &'static str, required: bool, kind: &'static str) -> AttrSpec {
    AttrSpec {
        name,
        required,
        kind,
    }
}

const STYLE_A: AttrSpec = a("style", false, "ref:style");
const INTENSITY_A: AttrSpec = a("intensity", false, "number:intensity");
const RATE_A: AttrSpec = a("rate", false, "number:rate");
const PITCH_A: AttrSpec = a("pitch", false, "number:pitch");
const GAIN_A: AttrSpec = a("gain", false, "number:gain");
const SRC_A: AttrSpec = a("src", false, "token");

pub(crate) const IMAGE_PATH: &str = r"^([a-zA-Z0-9äöüÄÖÜß_-][a-zA-Z0-9äöüÄÖÜß_ .-]*/)*[a-zA-Z0-9äöüÄÖÜß_-][a-zA-Z0-9äöüÄÖÜß_ .-]*[.](png|jpg|jpeg|webp|svg)$";
const BLOCKS: &[&str] = &[
    "heading",
    "scene",
    "say",
    "skip",
    "direction",
    "figure",
    "pause",
];
const SCENE_BLOCKS: &[&str] = &["heading", "say", "skip", "direction", "figure", "pause"];
const INLINE: &[&str] = &["em", "span", "pronounce", "verse", "pause"];

const fn el(
    name: &'static str,
    content: &'static str,
    children: &'static [&'static str],
    attrs: &'static [AttrSpec],
    spoken: bool,
) -> ElementSpec {
    ElementSpec {
        name,
        children,
        attrs,
        content,
        spoken,
    }
}

static ELEMENTS: [ElementSpec; 18] = [
    el(
        "book",
        "elements",
        &["meta", "roles", "styles", "body"],
        &[
            a("xmlns", true, "namespace"),
            a("version", true, "version"),
            a("lang", true, "lang"),
        ],
        false,
    ),
    el(
        "meta",
        "elements",
        &["title", "author", "source"],
        &[],
        false,
    ),
    el("title", "text", &[], &[], false),
    el("author", "text", &[], &[], false),
    el("source", "text", &[], &[], false),
    el("roles", "elements", &["role"], &[], false),
    el(
        "role",
        "empty",
        &[],
        &[
            a("id", true, "id"),
            a("name", true, "text"),
            a("description", false, "text"),
            a("default-style", false, "ref:style"),
            a("lang", false, "lang"),
        ],
        false,
    ),
    el("styles", "elements", &["style"], &[], false),
    el(
        "style",
        "empty",
        &[],
        &[
            a("id", true, "id"),
            a("description", false, "text"),
            a("extends", false, "ref:style"),
        ],
        false,
    ),
    el("body", "elements", &["chapter"], &[], false),
    el(
        "chapter",
        "elements",
        BLOCKS,
        &[a("id", true, "id"), a("title", true, "text"), STYLE_A],
        false,
    ),
    el(
        "scene",
        "elements",
        SCENE_BLOCKS,
        &[a("id", true, "id"), a("title", false, "text"), STYLE_A],
        false,
    ),
    el(
        "heading",
        "inline",
        INLINE,
        &[
            a("id", true, "id"),
            a("speak", false, "bool"),
            a("role", false, "ref:role"),
            a("lang", false, "lang"),
            SRC_A,
            STYLE_A,
            a("emotion", false, "enum:emotion"),
            a("blend", false, "enum:emotion"),
            INTENSITY_A,
            RATE_A,
            PITCH_A,
            GAIN_A,
        ],
        true,
    ),
    el(
        "say",
        "inline",
        INLINE,
        &[
            a("id", true, "id"),
            a("role", true, "ref:role"),
            a("lang", false, "lang"),
            SRC_A,
            STYLE_A,
            a("emotion", false, "enum:emotion"),
            a("blend", false, "enum:emotion"),
            INTENSITY_A,
            RATE_A,
            PITCH_A,
            GAIN_A,
        ],
        true,
    ),
    el(
        "skip",
        "text",
        &[],
        &[
            a("id", true, "id"),
            a("type", true, "token"),
            a("reason", true, "text"),
            SRC_A,
        ],
        false,
    ),
    el(
        "figure",
        "empty",
        &[],
        &[
            a("id", true, "id"),
            a("href", true, "image"),
            a("alt", true, "text"),
            a("caption", false, "text"),
            a("align", false, "enum:align"),
            a("width", false, "integer:percent"),
        ],
        false,
    ),
    el(
        "direction",
        "text",
        &[],
        &[a("id", true, "id"), SRC_A],
        false,
    ),
    el(
        "pause",
        "empty",
        &[],
        &[a("ms", true, "integer:pause_ms")],
        false,
    ),
];

/// Block-level and inline elements beyond the 18 above are listed in [`elements`].
static INLINE_ELEMENTS: [ElementSpec; 4] = [
    el(
        "em",
        "inline",
        &["em", "span", "pronounce", "pause"],
        &[a("level", false, "enum:em_level")],
        true,
    ),
    el(
        "span",
        "inline",
        &["em", "span", "pronounce", "pause"],
        &[a("lang", true, "lang")],
        true,
    ),
    el(
        "pronounce",
        "text",
        &[],
        &[
            a("as", false, "text"),
            a("ph", false, "text"),
            a("alphabet", false, "enum:alphabet"),
        ],
        true,
    ),
    el(
        "verse",
        "inline",
        &["em", "span", "pronounce", "pause"],
        &[],
        true,
    ),
];

static LIST_ELEMENTS: [ElementSpec; 2] = [
    el(
        "list",
        "elements",
        &["item"],
        &[
            a("xmlns", true, "namespace"),
            a("version", true, "version"),
            a("title", true, "text"),
        ],
        false,
    ),
    el(
        "item",
        "elements",
        &["book", "list"],
        &[
            a("id", true, "id"),
            a("next", false, "ref:item"),
            a("href", false, "path"),
        ],
        false,
    ),
];

/// All ONML 1.0 elements with their attributes and allowed children.
pub fn elements() -> Vec<ElementSpec> {
    ELEMENTS
        .iter()
        .chain(INLINE_ELEMENTS.iter())
        .chain(LIST_ELEMENTS.iter())
        .copied()
        .collect()
}

/// Exports the schema lists as JSON (`onml schema --json`).
pub fn schema_json() -> Json {
    let styles = standard_styles().iter().map(|s| {
        Json::obj([
            ("id", Json::str(s.id)),
            ("group", Json::Int(s.group.into())),
            ("label_en", Json::str(s.label_en)),
            ("label_de", Json::str(s.label_de)),
            (
                "needs_model_capability",
                Json::Bool(s.needs_model_capability),
            ),
        ])
    });
    let ranges = parameter_ranges().iter().map(|r| {
        Json::obj([
            ("name", Json::str(r.name)),
            ("min", Json::Num(r.min)),
            ("max", Json::Num(r.max)),
            ("default", Json::Num(r.default)),
            ("unit", Json::str(r.unit)),
        ])
    });
    let elems = elements().into_iter().map(|e| {
        let attrs = e.attrs.iter().map(|a| {
            Json::obj([
                ("name", Json::str(a.name)),
                ("required", Json::Bool(a.required)),
                ("kind", Json::str(a.kind)),
            ])
        });
        Json::obj([
            ("name", Json::str(e.name)),
            ("content", Json::str(e.content)),
            ("spoken", Json::Bool(e.spoken)),
            (
                "children",
                Json::arr(e.children.iter().map(|c| Json::str(*c))),
            ),
            ("attributes", Json::arr(attrs)),
        ])
    });
    let codes = ErrorCode::ALL.iter().map(|c| {
        Json::obj([
            ("code", Json::str(c.as_str())),
            ("message", Json::str(c.message())),
        ])
    });
    Json::obj([
        ("format", Json::str("onml")),
        ("image_path", Json::str(IMAGE_PATH)),
        ("roots", Json::arr(["book", "list"].map(Json::str))),
        (
            "list",
            Json::obj([
                (
                    "items",
                    Json::str("one or more; sibling IDs form one linear chain via next"),
                ),
                (
                    "target",
                    Json::str("exactly one relative .onml href, inline book or inline list"),
                ),
                (
                    "scope",
                    Json::str("IDs local to each list or book; next only targets siblings"),
                ),
                ("max_depth", Json::from(crate::list::MAX_LIST_DEPTH)),
                ("max_entries", Json::from(crate::list::MAX_ENTRIES)),
                ("max_bytes", Json::from(crate::list::MAX_TOTAL_BYTES)),
            ]),
        ),
        ("emotions", crate::emotion::vocabulary()),
        ("version", Json::Str(version::CURRENT.as_string())),
        ("namespace", Json::str(version::NAMESPACE)),
        ("default_style", Json::str(DEFAULT_STYLE)),
        ("standard_styles", Json::arr(styles)),
        ("parameter_ranges", Json::arr(ranges)),
        (
            "pause_ms",
            Json::obj([("min", Json::Int(0)), ("max", Json::Int(PAUSE_MS_MAX))]),
        ),
        (
            "em_levels",
            Json::arr(EmLevel::ALL.iter().map(|l| Json::str(l.as_str()))),
        ),
        (
            "alphabets",
            Json::arr(Alphabet::ALL.iter().map(|a| Json::str(a.as_str()))),
        ),
        ("required_roles", Json::arr([Json::str("narrator")])),
        ("id_pattern", Json::str("^[A-Za-z][A-Za-z0-9_-]*$")),
        ("max_id_length", Json::from(MAX_ID_LEN)),
        ("elements", Json::arr(elems)),
        ("error_codes", Json::arr(codes)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_names_are_unique_and_complete() {
        let mut ids: Vec<_> = standard_styles().iter().map(|s| s.id).collect();
        assert_eq!(ids.len(), 12);
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 12);
        assert!(is_standard_style(DEFAULT_STYLE));
        assert_eq!(standard_styles().iter().map(|s| s.group).max(), Some(6));
    }

    #[test]
    fn defaults_are_inside_their_ranges() {
        for r in parameter_ranges() {
            assert!(r.contains(r.default), "{}", r.name);
            assert!(!r.contains(f64::NAN));
        }
    }

    #[test]
    fn every_child_is_a_declared_element() {
        let all = elements();
        for e in &all {
            for c in e.children {
                assert!(all.iter().any(|x| x.name == *c), "{c}");
            }
        }
    }

    #[test]
    fn json_is_stable_and_contains_the_lists() {
        let s = schema_json().to_string();
        assert_eq!(s, schema_json().to_string());
        for needle in [
            "\"whispered\"",
            "\"namespace\":\"urn:opennarration:onml:1\"",
            "\"style_cycle\"",
            "\"pronounce\"",
        ] {
            assert!(s.contains(needle), "{needle}");
        }
    }
}
