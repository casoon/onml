---
title: Emotions and model fallback
description: Combine feelings, reject conflicting cues and report losses before synthesis.
order: 2
---

A speaker can feel worry and affection at the same time. A different case is worry turning
into relief. Use a blend for simultaneous feelings and separate lines for a transition.

```xml
<say id="s1" role="mira" emotion="fear.worry" blend="affection">Where were you?</say>
<say id="s2" role="mira" emotion="joy.relief">There you are.</say>
```

## From broad to specific

Choose any node on a path. Each dot means one refinement. The model may only recognize
a parent. This is a vocabulary for directing performances, not a theory of human psychology.

```text
neutral
joy        → relief → gratitude
           → delight → elation
sadness    → longing
           → grief → despair
fear       → worry → dread
           → panic
anger      → irritation
           → rage
surprise   → wonder
           → shock
affection  → tenderness
           → trust
disgust    → contempt
           → revulsion
calm       → serenity
           → confidence
```

## Rules for the 1.0 draft

1. An emotion is optional on a line or heading. A secondary feeling in `blend` requires
   a primary feeling in `emotion`. Both values must be known paths.
2. Start with the two paths. A rule for a node also matches its descendants.
   Check either order. The primary emotion retains priority during performance.
3. Reject an explicit denial first. Otherwise allow a listed combination.
   Reject all other pairs, including repetitions, two nodes from a single branch and neutral blends.

| First branch | Compatible branches before exclusions |
| --- | --- |
| joy | surprise, affection, calm, sadness |
| sadness | affection, fear, anger, calm |
| fear | surprise, affection, anger |
| anger | disgust |
| calm | affection |
| affection | surprise |
| surprise | disgust |
| joy.relief | fear.worry |

The excluded subtrees are `joy.delight.elation` with `sadness.grief`,
`joy.delight.elation` with `calm.serenity`, and `fear.panic` with `affection.trust`.
For example, relief with longing is valid. Elation with despair is rejected even though
the broad pair joy with sadness is allowed.

The [machine-readable tables](../../../schema/1.0/onml.json) are under `emotions`.
These rules govern emotion pairs. Style remains an independent direction.

## Negotiate a performance

A [capability file](../../../schema/1.0/model.json) identifies one model revision, its
supported paths and the exact ordered pairs it can mix. Use measured capabilities.
The supplied profile is fictional. It makes no claim about a particular speech model.

```sh
onml plan model.json dialog.onml
onml plan --strict model.json dialog.onml
```

The planner validates the manuscript first. An invalid pair is always an error.
For a valid line it tries the exact primary, then each parent in turn.
For that selected primary it tries the exact secondary, then each parent supported as a pair.
It drops an unavailable secondary. If no primary matches, both cues are omitted.
It never changes speakers or substitutes a sibling emotion.

Each segment reports the requested and selected pair. A null value means no cue.
The sample reduces `fear.worry.dread` with `affection` to `fear` alone.
Strict mode reports the proposed changes, returns `accepted: false` and exits with status 1.
The plan covers emotions only. Casting, pacing and synthesis belong to the adapter.

[Capability input schema](../../../schema/1.0/capability.schema.json)

[Deutsch](/onml/de/docs/reference/emotions/)
