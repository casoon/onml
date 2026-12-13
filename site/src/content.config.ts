import { docsCollection } from '@casoon/pages-theme/content';

const base = process.env.ONML_LANG === 'de' ? '../docs-de' : '../docs';
export const collections = { docs: docsCollection({ base }) };
