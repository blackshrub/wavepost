import { defineCollection } from 'astro:content';
import { glob } from 'astro/loaders';

// The pages come from docs/ of the repository, so that every sentence stands in one place.
const id = ({ entry }: { entry: string }) => entry.replace(/\.md$/, '');
export const collections = {
  docs: defineCollection({ loader: glob({ base: '../docs', pattern: ['**/*.md', '!releases/**'], generateId: id }) }),
  releases: defineCollection({ loader: glob({ base: '../docs/releases', pattern: '*.md', generateId: id }) }),
};
