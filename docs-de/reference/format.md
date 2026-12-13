---
title: Aufbau eines ONML-Buchs
description: Elemente, IDs und unterschiedliche Ausgaben für EPUB und Hörbuch.
order: 1
---

ONML verwendet UTF-8 und den XML-Namensraum `urn:opennarration:onml:1`.
Der Namensraum benennt die Hauptversion, das Wurzelelement die genaue Fassung.
Für die Sprache eignen sich etwa `de`, `de-AT` oder `en-GB`.
Ein Werk kann auch mit einer [Liste](../lists/) beginnen.

```xml
<book xmlns="urn:opennarration:onml:1" version="1.0" lang="de">
  <meta><title>Die Überfahrt</title></meta>
  <roles><role id="narrator" name="Erzählerin"/></roles>
  <body>
    <chapter id="c1" title="Morgen">
      <say id="s1" role="narrator">Das letzte Boot war fort.</say>
    </chapter>
  </body>
</book>
```

## Reihenfolge im Buch

1. **meta** braucht einen Titel. Autor und Quelle sind optional. Jedes Feld kommt höchstens einmal vor.
2. **roles** enthält die Rollen mit ID und Anzeigenamen, darunter die Pflichtrolle `narrator`.
   Beschreibung und Standardstil sind optional. Die Produktion wählt die Stimmen.
3. **styles** kann eigene Stile mit ID, Beschreibung und Elternstil in `extends` enthalten.
   Standardnamen sind reserviert. Vererbungsschleifen sind ungültig.
4. **body** enthält Kapitel mit ID und Titel. Szenen gruppieren Blöcke innerhalb eines Kapitels.
   Szenen dürfen keine weiteren Szenen enthalten.

IDs sind pro Buch eindeutig. Beginne mit einem ASCII-Buchstaben und verwende danach
ASCII-Buchstaben, Ziffern, Unterstriche oder Bindestriche. Die Höchstlänge beträgt
64 Zeichen. Behalte IDs bei Korrekturen bei, damit Aufnahmen und Anmerkungen zugeordnet
bleiben. `src` kann den ursprünglichen Textblock kennzeichnen.

## Eine Quelle für zwei Ausgaben

| Element | Lesefassung in XHTML | Vertonung |
| --- | --- | --- |
| say | Rollenname und Text, bei Erzählung nur Text | Text mit der zugewiesenen Stimme |
| heading | Überschrift | Gesprochen, außer bei `speak="false"` |
| figure | Bild mit Alternativtext und optionaler Bildunterschrift | Stumm, im Verlustbericht aufgeführt |
| direction | Kursive Regieanweisung | Stumm, Freitext wird nicht automatisch gedeutet |
| skip | Ausgangstext zur Prüfung | Stumm, Typ und Grund erforderlich |
| pause | Kein sichtbarer Text | 0 bis 30000 Millisekunden Stille |
| pronounce | Originalschreibweise | Aussprache aus `as` und/oder Lautschrift in `ph` (`alphabet`: `ipa`, `x-sampa`) |
| em | Hervorhebung bei moderate und strong | Betonungsstufe |
| span | Sprachauszeichnung im Text (`xml:lang`) | Sprachwechsel im Satz (`<lang xml:lang="...">`) |
| verse | Zeilenumbrüche bleiben erhalten | Vers mit ausdrücklich gesetzten Pausen |

```sh
onml xhtml dialog.onml > dialog.xhtml
onml ssml dialog.onml > dialog.ssml
```

Ändere den Text im [Manuskript](../../../../schema/1.0/dialog.onml) und erzeuge beide
Ausgaben erneut. Die [XHTML-Lesefassung](../../../../schema/1.0/dialog.xhtml) behält
Kapitel- und Segment-IDs. Prüfe vor Veröffentlichung insbesondere `skip`. Ein separates
Werkzeug ergänzt Navigation und Metadaten und packt das EPUB. Die
[SSML-Fassung](../../../../schema/1.0/dialog.ssml) verliert Rollen und Emotionen.
Für die Besetzung bleibt ONML maßgeblich. `onml ssml --json` (und `to_ssml` in Rust) meldet die Verluste.

## Bilder im Kapitel

Ein `figure` steht als eigener Block im Kapitel oder in einer Szene, auch zwischen
zwei Absätzen. Die Position im XML bestimmt die Lesereihenfolge.

```xml
<say id="s1" role="narrator">Die Tür stand offen.</say>
<figure id="f1" href="bilder/kai.png"
        alt="Vom Steg führt eine nasse Fußspur zur offenen Tür."
        caption="Am Kai" align="right" width="60"/>
<say id="s2" role="narrator">Drinnen brannte Licht.</say>
```

- `id`, `href` und ein aussagekräftiger, nicht leerer Alternativtext in `alt` sind Pflicht.
  `caption` ergänzt eine sichtbare Bildunterschrift. Erzählrelevante Informationen
  gehören auch in den gesprochenen Text.
- `width` gibt die Breite als ganze Prozentzahl von 1 bis 100 an. Standard ist 100.
  `align` setzt den Bildblock links, mittig oder rechts mit `left`, `center` (Standard)
  oder `right`. Das Seitenverhältnis bleibt erhalten. Der Text fließt darunter weiter.
- Der Pfad beginnt im Ordner der ONML-Datei. Nutze Unterordner mit `/` und die
  Endungen `.png`, `.jpg`, `.jpeg`, `.webp` oder `.svg`. Zulässig sind ASCII-Buchstaben,
  Ziffern, deutsche Umlaute, ß, Bindestrich, Unterstrich sowie Punkte und Leerzeichen
  im Namen. Kein Pfadteil beginnt mit Punkt oder Leerzeichen. URLs sind ausgeschlossen.
- `validate --recursive` prüft Existenz und Projektgrenze, keine Bildinhalte.
  `bundle` passt die Pfade an den Einstiegsordner an. Die Dateien bleiben extern.
  Lege das XHTML neben die Quelle oder passe die Verweise an. Beim EPUB-Bau
  muss jede Bilddatei auch ins Paket und dessen Manifest.

## Sprechweise

Ein Segment kann Sprache (`lang`), Stil, Intensität (0–1), Tempo (0,5–2), Tonhöhe (−6 bis 6 Halbtöne)
und Pegel (−12 bis 6 dB) festlegen. Die gesprochene Sprache vererbt sich über `book` → `role` → `say`/`heading`
und kann innerhalb eines Satzes mit `<span lang="...">` gewechselt werden. Standardstile beschreiben Vortragsweise und Register
(`narrative`, `whispered`, `ironic`, …) unabhängig von Emotionen. Beim Stil überschreibt jede
genauere Angabe die vorherige. Es gelten nacheinander Dokumentstandard, Rollenstandard, Kapitel,
Szene und Segment. [Emotionen](../emotions/) gelten nur im jeweiligen Segment.
Eine Regieanweisung allein ändert diese Werte nicht.

[Alle Elemente und Attribute](../../../../schema/1.0/onml.json)

[English](/onml/docs/reference/format/)
