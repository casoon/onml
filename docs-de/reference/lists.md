---
title: Listen und Lesereihenfolge
description: Eingebettete Bücher und verlinkte ONML-Dateien über next anordnen.
order: 4
---

Ein Werk beginnt mit `book` oder `list`. Jede Liste braucht einen Titel, eine Version
und mindestens ein `item`. Eingebettete Bücher und Listen erben den Namensraum
und tragen eine eigene Version. Jeder Eintrag hat eine ID und genau ein Ziel.
Verweise mit `href` auf eine lokale Datei oder bette ein vollständiges `book`
oder eine `list` ein. Jedes Buch definiert seine eigenen Rollen, Stile und IDs.

```xml
<list xmlns="urn:opennarration:onml:1" version="1.0" title="Am Hafen">
  <item id="ende" href="Kapitel 2/ende.onml"/>
  <item id="anfang" next="ende" href="anfang.onml"/>
</list>
```

## Reihenfolge ändern

Für Einträge gelten die ID-Regeln des Buchs. Eine ID muss innerhalb ihrer Liste
eindeutig sein. Nur `next` legt die Reihenfolge fest und verweist auf eine ID
derselben Ebene. Der Vorgänger ist der Eintrag, dessen `next` auf die eigene ID zeigt.
Genau ein Eintrag hat keinen Vorgänger. Von dort muss die Kette jeden Eintrag genau
einmal erreichen. Der letzte hat kein `next`. Ein einzelner Eintrag ist zugleich
Anfang und Ende. Unbekannte Ziele, mehrere Vorgänger, getrennte Ketten und Schleifen sind Fehler.

Eine Unterliste wird vollständig gelesen, bevor es auf der übergeordneten Ebene weitergeht.
Um das Beispiel umzudrehen, entferne `next` bei `anfang` und setze bei `ende`
das Attribut `next="anfang"`. Die Position der XML-Zeilen spielt keine Rolle.
In Rust kannst du `List.entries` umstellen. `Work::to_xml` erzeugt die Verweise daraus.

## Pfade und Grenzen

Pfade beginnen im Ordner der verweisenden Datei. Trenne Ordner mit `/` und
verwende die Endung `.onml`. Schreibe Leerzeichen direkt. Absolute Pfade, URLs,
leere Pfadteile, Rückstriche, Doppelpunkte, Steuerzeichen, `%`, `?` und `#` sind unzulässig.
Auch nach Auflösung symbolischer Links muss das Ziel im Verzeichnisbaum der
Einstiegsdatei liegen. Innerhalb dieser Grenze darf eine Unterliste mit
`../dialog.onml` eine Ebene höher verweisen. Die aktive Verweiskette darf dieselbe
Datei nur einmal enthalten. Getrennte Zweige dürfen sie erneut verwenden.

```sh
onml validate --json collection.onml
onml validate --recursive collection.onml
onml order collection.onml
onml sort collection.onml > sortiert.onml
onml bundle collection.onml > gesamt.onml
```

Die erste Prüfung und `sort` bleiben in einer Datei. Speichere die sortierte Fassung
neben dem Original, damit relative Pfade gültig bleiben. Die rekursive Prüfung folgt
den Verweisen und meldet bei Fehlern den Pfad der Eintrags-IDs. `order` liefert
Buchtitel und ID-Pfade. `bundle` bettet alle Ziele ein und prüft das Ergebnis erneut.

Beim Auflösen gelten höchstens 16 Listenebenen, 4096 Einträge und 128 MiB Eingabe
einschließlich mehrfach gelesener Dateien. Pro XML-Datei gelten 32 MiB und Tiefe 32.

Vergleiche [Einstieg](../../../../schema/1.0/collection.onml),
[Unterliste](../../../../schema/1.0/parts/quay.onml) und
[Einzeldatei](../../../../schema/1.0/standalone.onml).
Für die Ausgabe verarbeitest du [jedes Buch](../format/) in Lesereihenfolge.

[English](/onml/docs/reference/lists/)
