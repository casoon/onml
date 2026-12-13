//! ONML direction vocabulary. A dot separates successive refinements.
use crate::{ErrorCode, Json};
pub const EMOTIONS: &[&str] = &[
    "neutral",
    "joy",
    "joy.relief",
    "joy.relief.gratitude",
    "joy.delight",
    "joy.delight.elation",
    "sadness",
    "sadness.longing",
    "sadness.grief",
    "sadness.grief.despair",
    "fear",
    "fear.worry",
    "fear.worry.dread",
    "fear.panic",
    "anger",
    "anger.irritation",
    "anger.rage",
    "surprise",
    "surprise.wonder",
    "surprise.shock",
    "affection",
    "affection.tenderness",
    "affection.trust",
    "disgust",
    "disgust.contempt",
    "disgust.revulsion",
    "calm",
    "calm.serenity",
    "calm.confidence",
];
const ALLOW: &[(&str, &str)] = &[
    ("joy", "surprise"),
    ("joy", "affection"),
    ("joy", "calm"),
    ("joy", "sadness"),
    ("sadness", "affection"),
    ("sadness", "fear"),
    ("sadness", "anger"),
    ("sadness", "calm"),
    ("fear", "surprise"),
    ("fear", "affection"),
    ("fear", "anger"),
    ("anger", "disgust"),
    ("calm", "affection"),
    ("affection", "surprise"),
    ("surprise", "disgust"),
    ("joy.relief", "fear.worry"),
];
const DENY: &[(&str, &str)] = &[
    ("joy.delight.elation", "sadness.grief"),
    ("joy.delight.elation", "calm.serenity"),
    ("fear.panic", "affection.trust"),
];
fn under(child: &str, parent: &str) -> bool {
    child == parent
        || child
            .strip_prefix(parent)
            .is_some_and(|s| s.starts_with('.'))
}
/// Only declared, cross-branch pairs are allowed. Denials win at every depth.
pub fn compatible(a: &str, b: &str) -> bool {
    let matches =
        |(x, y): &(&str, &str)| (under(a, x) && under(b, y)) || (under(b, x) && under(a, y));
    EMOTIONS.contains(&a)
        && EMOTIONS.contains(&b)
        && ALLOW.iter().any(matches)
        && !DENY.iter().any(matches)
}

pub(crate) fn check(
    primary: Option<&str>,
    secondary: Option<&str>,
) -> Result<(), (ErrorCode, &'static str)> {
    for (name, value) in [("emotion", primary), ("blend", secondary)] {
        if value.is_some_and(|s| !EMOTIONS.contains(&s)) {
            return Err((ErrorCode::UnknownEmotion, name));
        }
    }
    match (primary, secondary) {
        (None, Some(_)) => Err((ErrorCode::MissingEmotion, "blend")),
        (Some(a), Some(b)) if !compatible(a, b) => Err((ErrorCode::EmotionConflict, "blend")),
        _ => Ok(()),
    }
}

pub(crate) fn vocabulary() -> Json {
    let pairs = |list: &[(&str, &str)]| {
        Json::arr(
            list.iter()
                .map(|(a, b)| Json::arr([Json::str(*a), Json::str(*b)])),
        )
    };
    Json::obj([
        ("paths", Json::arr(EMOTIONS.iter().copied().map(Json::str))),
        ("separator", Json::str(".")),
        ("allow_subtrees", pairs(ALLOW)),
        ("deny_subtrees", pairs(DENY)),
        ("symmetric", Json::Bool(true)),
        ("precedence", Json::str("deny > allow > reject")),
        ("blend_requires", Json::str("emotion")),
        (
            "fallback",
            Json::str(
                "nearest supported primary ancestor, then nearest compatible supported secondary ancestor, then omit unsupported cues; strict rejects any loss",
            ),
        ),
    ])
}

/// Capabilities attested by a particular engine adapter for one revision.
#[derive(serde::Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    pub model: String,
    pub emotions: Vec<String>,
    /// Explicit ordered pairs, primary first. Empty for single-emotion engines.
    pub blends: Vec<[String; 2]>,
}

fn ancestors(s: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(s), |p| p.rsplit_once('.').map(|(parent, _)| parent))
}

impl Capabilities {
    pub fn validate(&self) -> bool {
        !self.model.trim().is_empty()
            && self.emotions.iter().all(|v| EMOTIONS.contains(&v.as_str()))
            && self.blends.iter().all(|[a, b]| {
                self.emotions.contains(a) && self.emotions.contains(b) && compatible(a, b)
            })
    }
    /// Input must already have passed document and capability validation.
    pub fn select<'a>(
        &self,
        primary: &'a str,
        blend: Option<&'a str>,
    ) -> (Option<&'a str>, Option<&'a str>) {
        let selected = ancestors(primary).find(|p| self.emotions.iter().any(|e| e == p));
        let secondary = selected.and_then(|p| {
            blend.and_then(|s| {
                ancestors(s).find(|b| self.blends.iter().any(|[x, y]| x == p && y == b))
            })
        });
        (selected, secondary)
    }
}
