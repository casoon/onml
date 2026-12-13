---
title: Emotionen und Modellgrenzen
description: Gefühle kombinieren, Widersprüche erkennen und vor der Aufnahme Ersatzwerte prüfen.
order: 2
---

Mira kann gleichzeitig besorgt und liebevoll sein. Weicht die Sorge später der
Erleichterung, beginnt ein neues Segment.

```xml
<say id="s1" role="mira" emotion="fear.worry" blend="affection">Wo warst du?</say>
<say id="s2" role="mira" emotion="joy.relief">Da bist du ja.</say>
```

## Vom Oberbegriff zur Nuance

Jeder Baumknoten ist wählbar. Ein Punkt verfeinert den Begriff. Das Modell
kennt möglicherweise nur den Oberbegriff. Der Baum dient der Sprechregie.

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

## Regeln für den Entwurf 1.0

1. `emotion` ist bei Rede und Überschriften optional. `blend` braucht eine
   Hauptemotion in `emotion`. Beide Pfade müssen bekannt sein.
2. Regeln gelten für den jeweiligen Knoten und seine Nachkommen in beiden
   Reihenfolgen. Bei der Wiedergabe hat die Hauptemotion Vorrang.
3. Ein ausdrücklicher Ausschluss hat Vorrang. Sonst gelten die erlaubten Paare
   der Tabelle. Alle übrigen Paare sind ungültig, auch Wiederholungen, zwei Knoten
   desselben Hauptzweigs und Mischungen mit `neutral`.

| Erster Zweig | Kombinierbar vor Ausschlüssen |
| --- | --- |
| joy | surprise, affection, calm, sadness |
| sadness | affection, fear, anger, calm |
| fear | surprise, affection, anger |
| anger | disgust |
| calm | affection |
| affection | surprise |
| surprise | disgust |
| joy.relief | fear.worry |

Ausgeschlossen sind die Teilbäume `joy.delight.elation` mit `sadness.grief`,
`joy.delight.elation` mit `calm.serenity` und `fear.panic` mit `affection.trust`.
Erleichterung und Sehnsucht passen zusammen. Überschwang und Verzweiflung
sind ausgeschlossen, obwohl Freude und Traurigkeit grundsätzlich kombinierbar sind.

Die [Regeltabellen](../../../../schema/1.0/onml.json) stehen unter `emotions`.
Der Sprechstil bleibt unabhängig davon.

## Ersatzwerte vor der Aufnahme prüfen

Ein [Modellprofil](../../../../schema/1.0/model.json) nennt die Modellrevision,
unterstützte Pfade und genaue geordnete Paare. Das Beispiel ist fiktiv.
Verwende für die Produktion gemessene Fähigkeiten.

```sh
onml plan model.json dialog.onml
onml plan --strict model.json dialog.onml
```

Die Planung prüft zuerst das Manuskript. Eine unzulässige Mischung bleibt ein Fehler.
Bei gültigen Angaben sucht sie zuerst die Hauptemotion und dann schrittweise deren
Eltern. Für die gewählte Hauptemotion prüft sie die Nebenemotion und deren Eltern
als Paar. Fehlt eine passende Mischung, entfällt die Nebenemotion. Fehlt schon die
Hauptemotion, entfallen beide. Die Rolle bleibt erhalten. Ein Wechsel zu einem
Nachbarzweig ist ausgeschlossen.

Pro Segment stehen Wunsch und Auswahl im Plan. `null` bedeutet keine Vorgabe.
Das Beispiel reduziert `fear.worry.dread` mit `affection` auf `fear`.
Der strenge Modus meldet die Abweichungen, gibt `accepted: false` aus und endet mit
Status 1. Die Planung betrifft Emotionen. Besetzung, Tempo und Synthese übernimmt
der Adapter.

[JSON-Schema für Modellprofile](../../../../schema/1.0/capability.schema.json)

[English](/onml/docs/reference/emotions/)
