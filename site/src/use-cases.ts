import { url } from '@casoon/pages-theme/url';
import type { UseCase } from '@casoon/pages-theme/use-cases';
import { readFileSync } from 'node:fs';

const de = url().endsWith('/de/');
const root = url().replace(/de\/$/, '');
const t = (en: string, german: string) => de ? german : en;
const file = (name: string, label = name) => ({label, href: root + 'schema/1.0/' + name});
export const lead = t(
  'Keep one ONML manuscript as the source of truth. Follow a line from the written scene to the recording, or assemble a whole book from separate files.',
  'Das ONML-Manuskript bleibt die verbindliche Quelle. Verfolge eine Zeile von der Buchseite bis zur Aufnahme oder setze ein ganzes Werk aus einzelnen Dateien zusammen.'
);
const data = [
  ['dialog', t('Stage dialogue','Bühnendialog'), t('One scene for EPUB and audio','Eine Szene für EPUB und Hörbuch'),
   t('The XHTML chapter shows Mira’s name and the stage direction. The SSML contains her question and a 450 ms pause. A publishing tool adds navigation and metadata and packages the EPUB.',
     'Im XHTML-Kapitel stehen Miras Name und die Regieanweisung. Die Sprechfassung enthält ihre Frage und 450 ms Pause. Ein Publikationswerkzeug ergänzt Navigation und Metadaten und erzeugt das EPUB.')],
  ['collection', t('Multipart work','Mehrteiliges Werk'), t('Put chapters in reading order','Kapitel in Lesereihenfolge bringen'),
   t('Follow next from start to middle to end. The middle part opens a nested list. Compare the linked project with the self-contained file.',
     'Folge next von start über middle bis end. Der Mittelteil öffnet eine Unterliste. Vergleiche die verlinkte Fassung mit der vollständigen Einzeldatei.')],
  ['video', t('Video narration','Videokommentar'), t('Separate the shot from the voice-over','Kamera und Sprecherin getrennt führen'),
   t('Put camera instructions in direction. Only the accompanying line is spoken.', 'Schreibe die Kameraanweisung in direction. Die Sprecherin liest nur den Begleittext.')],
  ['audiobook', t('Audiobook','Hörbuch'), t('Carry a change of mood across a paragraph','Die Stimmung im Absatz wechseln'),
   t('Keep the same narrator throughout. Add relief and longing when the letter arrives.', 'Eine Erzählerin spricht den gesamten Absatz. Als der Brief eintrifft, mischt sich Erleichterung mit Sehnsucht.')],
];
export const useCases: UseCase[] = data.map(([slug,eyebrow,title,body]) => {
  const name = slug + '.onml';
  const code = readFileSync('public/schema/1.0/' + name, 'utf8');
  const links = [file(name)];
  if (slug === 'collection') {
    links.push(file('audiobook.onml'),file('parts/quay.onml'),file('dialog.onml'),file('standalone.onml'),
      {label:t('List rules','Listenregeln'),href:url('docs/reference/lists/')});
  } else links.push(file(slug + '.json'));
  if (slug === 'dialog') links.push(file('dialog.xhtml'),file('dialog.ssml'),
    {label:de?'English':'Deutsch',href:root+(de?'':'de/')+'use-cases/'});
  return {slug,eyebrow,title,body,code:{title:name,lang:'xml',label:'XML',code},links};
});
export const tradeoffs = {
  title:t('Production steps','Schritte für die Produktion'),
  items:de ? ['Weise jeder Rolle eine Stimme zu.','Prüfe vor der Aufnahme, welche Gefühle das Modell ausdrücken kann.','Prüfe Kapitelabfolge, Lesefassung und Inhaltsverzeichnis vor dem EPUB-Export.']
    : ['Assign a voice to each role.','Check which emotions the model supports before recording.','Review the chapters, reading view and table of contents before EPUB export.']
};
