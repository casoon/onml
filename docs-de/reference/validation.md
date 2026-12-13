---
title: Manuskripte prüfen
description: Schemata im Editor, lokale Prüfung und Fehlerdiagnosen für ONML 1.0.
order: 3
---

## Feste Pfade für Editoren

Ordne `*.onml` im Editor einer Grammatik zu. Die folgenden Pfade sind für
Version 1.0 vorgesehen. Verwende offline eine lokale Kopie mit festem Stand.

- [RELAX NG](../../../../schema/1.0/onml.rng) unter `https://casoon.github.io/onml/schema/1.0/onml.rng`
- [XML Schema](../../../../schema/1.0/onml.xsd) unter `https://casoon.github.io/onml/schema/1.0/onml.xsd`
- [Vokabular](../../../../schema/1.0/onml.json) unter `https://casoon.github.io/onml/schema/1.0/onml.json`

Der Namensraum kennzeichnet das Format. Die URL bezeichnet die Schemadatei.
Konfiguriere diese Zuordnung außerhalb des Manuskripts. ONML lehnt
Verarbeitungsanweisungen und zusätzliche Namensraumattribute wie `xsi:schemaLocation`
ab. Die CLI lädt keine Schemata herunter.

## Drei Prüfschritte

1. XML prüft zusammengehörige Tags, Anführungszeichen und Entitäten.
2. Beide Grammatiken prüfen die Struktur. XSD prüft zusätzlich IDs und Rollenverweise.
   RELAX NG prüft, dass ein Listeneintrag genau ein Ziel enthält.
3. Der Rust-Validator entscheidet über die Gültigkeit. Er prüft auch die Erzählrolle,
   zyklische Stile, leere Rede, Gefühle, Kodierung und die Reihenfolge in [Listen](../lists/).

```sh
onml validate --json dialog.onml
xmllint --nonet --noout --relaxng onml.rng dialog.onml
xmllint --nonet --noout --schema onml.xsd dialog.onml
onml validate --recursive collection.onml
```

Prüfe fremde Eingaben zuerst mit dem begrenzten Rust-Parser. DTDs, eigene Entitäten,
XInclude und Verarbeitungsanweisungen sind unzulässig. Pro Datei gelten 32 MiB,
Tiefe 32, eine Million Knoten und 32 Attribute je Element. Beim Lesen alter Bücher
mit NFML oder OAML erscheint eine Warnung. Die Ausgabe verwendet ONML.

## Diagnosen

Status 0 bedeutet Erfolg. Status 1 meldet ein ungültiges Manuskript oder die Ablehnung
eines strengen Plans. Status 2 steht für Befehls-, Datei- oder JSON-Eingabefehler.
`validate --json` liefert `valid`, `diagnostics` und `warnings`. Diagnosen enthalten
stabile Codes und, soweit verfügbar, Zeile, Spalte, Element, ID und Attribut.
Zeile und Spalte beginnen bei eins.

Bis zur Veröffentlichung kann sich der Entwurf ändern. Veröffentlichte Fassungen
behalten ihre Pfade. Eine inkompatible Hauptversion erhält einen neuen Namensraum.
Das Rust-Paket hat eine eigene Versionsnummer.

[English](/onml/docs/reference/validation/)
