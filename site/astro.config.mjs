import casoonPages from '@casoon/pages-theme';
import { defineConfig } from 'astro/config';

const de = process.env.ONML_LANG === "de";
export default defineConfig({
  site: 'https://casoon.github.io/onml',
  base: de ? '/onml/de/' : '/onml/',
  outDir: de ? './dist/de' : './dist',
  cacheDir: de ? './node_modules/.astro-de' : './node_modules/.astro',
  integrations: [casoonPages({
    name: 'ONML',
    lang: de ? 'de' : 'en',
    docsDir: de ? 'docs-de' : 'docs',
    description: de ? 'ONML ist das gemeinsame Quellformat für EPUB, Hörbuch und Videokommentar.' : 'ONML is a shared source format for EPUB, audiobooks and video narration.',
    tagline: 'Open Narration Markup Language',
    version: false, license: 'Apache-2.0', catalog: false, showcase: false,
    logo: {light:'onml.svg',dark:'onml-dark.svg',height:28},
    favicon:{svg:'mark.svg'},
    docsGroups: {guides:de?'Erstellung':'Authoring',reference:'ONML 1.0'},
    llms: {summary:de?'Nutze die Anleitung zur Erstellung mit KI und prüfe das Manuskript mit der Rust-CLI.':'Start with the AI authoring guide. Use the versioned JSON input schema and validate with the Rust CLI before rendering.'},
  })],
});
