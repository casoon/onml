// Adapted from nifelheim-onml for the standalone ONML 1.0 draft. See NOTICE.
//! Deterministic parameter resolution:
//! global defaults -> role default style -> chapter style -> scene style -> segment attributes.
//! A set segment style replaces the inherited style; every other explicit attribute overrides
//! only its own value. Local changes end after the segment.

use crate::{
    ast::{Block, Document, Params},
    schema::{DEFAULT_STYLE, GAIN, INTENSITY, PITCH, RATE},
};

/// Level of the chain a value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Default,
    Role,
    Chapter,
    Scene,
    Segment,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub emotion: Option<String>,
    pub blend: Option<String>,
    pub style: String,
    pub intensity: f64,
    pub rate: f64,
    pub pitch: f64,
    pub gain: f64,
    pub style_source: Source,
    pub intensity_source: Source,
    pub rate_source: Source,
    pub pitch_source: Source,
    pub gain_source: Source,
}

/// Resolves one segment. Priority: default -> role -> chapter -> scene -> segment.
pub fn resolve_params(
    role_default_style: Option<&str>,
    chapter_style: Option<&str>,
    scene_style: Option<&str>,
    segment: &Params,
) -> Resolved {
    let mut r = Resolved {
        emotion: segment.emotion.clone(),
        blend: segment.blend.clone(),
        style: DEFAULT_STYLE.to_owned(),
        intensity: INTENSITY.default,
        rate: RATE.default,
        pitch: PITCH.default,
        gain: GAIN.default,
        style_source: Source::Default,
        intensity_source: Source::Default,
        rate_source: Source::Default,
        pitch_source: Source::Default,
        gain_source: Source::Default,
    };
    let styles = [
        (role_default_style, Source::Role),
        (chapter_style, Source::Chapter),
        (scene_style, Source::Scene),
        (segment.style.as_deref(), Source::Segment),
    ];
    for (style, source) in styles {
        if let Some(s) = style {
            r.style = s.to_owned();
            r.style_source = source;
        }
    }
    for (value, slot, slot_source) in [
        (segment.intensity, &mut r.intensity, &mut r.intensity_source),
        (segment.rate, &mut r.rate, &mut r.rate_source),
        (segment.pitch, &mut r.pitch, &mut r.pitch_source),
        (segment.gain, &mut r.gain, &mut r.gain_source),
    ] {
        if let Some(v) = value {
            *slot = v;
            *slot_source = Source::Segment;
        }
    }
    r
}

/// A spoken segment with its resolved parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedSegment {
    pub id: String,
    pub role: String,
    pub lang: String,
    pub lang_source: Source,
    pub resolved: Resolved,
}

/// Resolves every spoken segment (`say` and `heading speak="true"`) in document order.
/// A heading without role is spoken by `narrator`.
/// Language inherits: book -> role -> segment.
pub fn resolve_document(doc: &Document) -> Vec<ResolvedSegment> {
    let role_info = |role: &str| {
        doc.roles
            .iter()
            .find(|r| r.id == role)
            .map(|r| (r.default_style.as_deref(), r.lang.as_deref()))
            .unwrap_or((None, None))
    };
    let mut out = Vec::new();
    for ch in &doc.chapters {
        walk(
            &ch.blocks,
            &doc.lang,
            ch.style.as_deref(),
            None,
            &role_info,
            &mut out,
        );
    }
    out
}

fn walk<'a>(
    blocks: &'a [Block],
    doc_lang: &str,
    chapter: Option<&str>,
    scene: Option<&str>,
    role_info: &impl Fn(&str) -> (Option<&'a str>, Option<&'a str>),
    out: &mut Vec<ResolvedSegment>,
) {
    for b in blocks {
        let (id, role, seg_lang, params) = match b {
            Block::Scene(s) => {
                walk(
                    &s.blocks,
                    doc_lang,
                    chapter,
                    s.style.as_deref(),
                    role_info,
                    out,
                );
                continue;
            }
            Block::Say(s) => (&s.id, s.role.as_str(), s.lang.as_deref(), &s.params),
            Block::Heading(h) if h.speak => (
                &h.id,
                h.role.as_deref().unwrap_or("narrator"),
                h.lang.as_deref(),
                &h.params,
            ),
            _ => continue,
        };
        let (role_style, role_lang) = role_info(role);
        let (lang, lang_source) = if let Some(l) = seg_lang {
            (l.to_owned(), Source::Segment)
        } else if let Some(l) = role_lang {
            (l.to_owned(), Source::Role)
        } else {
            (doc_lang.to_owned(), Source::Default)
        };
        out.push(ResolvedSegment {
            id: id.clone(),
            role: role.to_owned(),
            lang,
            lang_source,
            resolved: resolve_params(role_style, chapter, scene, params),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(style: Option<&str>, rate: Option<f64>) -> Params {
        Params {
            style: style.map(str::to_owned),
            rate,
            ..Params::default()
        }
    }

    #[test]
    fn defaults_apply_when_nothing_is_set() {
        let r = resolve_params(None, None, None, &Params::default());
        assert_eq!(r.style, "narrative");
        assert_eq!((r.intensity, r.rate, r.pitch, r.gain), (0.5, 1.0, 0.0, 0.0));
        assert_eq!(r.style_source, Source::Default);
    }

    #[test]
    fn chain_order_for_style() {
        let none = Params::default();
        let r = resolve_params(Some("r"), None, None, &none);
        assert_eq!((r.style.as_str(), r.style_source), ("r", Source::Role));
        let r = resolve_params(Some("r"), Some("c"), None, &none);
        assert_eq!((r.style.as_str(), r.style_source), ("c", Source::Chapter));
        let r = resolve_params(Some("r"), Some("c"), Some("s"), &none);
        assert_eq!((r.style.as_str(), r.style_source), ("s", Source::Scene));
        let r = resolve_params(Some("r"), Some("c"), Some("s"), &p(Some("seg"), None));
        assert_eq!((r.style.as_str(), r.style_source), ("seg", Source::Segment));
    }

    #[test]
    fn explicit_attributes_override_only_their_own_value() {
        let r = resolve_params(Some("r"), None, None, &p(None, Some(0.9)));
        assert_eq!(r.style, "r");
        assert_eq!((r.rate, r.rate_source), (0.9, Source::Segment));
        assert_eq!((r.intensity, r.intensity_source), (0.5, Source::Default));
    }

    #[test]
    fn local_changes_end_after_the_segment() {
        let none = Params::default();
        let a = resolve_params(None, None, None, &p(Some("whispered"), Some(0.8)));
        let b = resolve_params(None, None, None, &none);
        assert_eq!(a.style, "whispered");
        assert_eq!((b.style.as_str(), b.rate), ("narrative", 1.0));
    }
}
