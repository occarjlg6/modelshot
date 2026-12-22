import { defineCollection } from 'astro:content';
import { z } from 'astro/zod';
import { docs, legal } from './lib/docs-loader';

export const collections = {
  docs: defineCollection({
    loader: docs(),
    schema: z.object({
      language: z.string(),
      chapter: z.string(),
      slug: z.string(),
      title: z.string(),
      description: z.string(),
      /** Place of the page in the whole documentation. */
      order: z.number(),
      /** The sections of the page, for "On this page". */
      sections: z.array(z.object({ id: z.string(), title: z.string() })),
      /** Whether the text is English because no translation exists. */
      untranslated: z.boolean(),
      /** Whether it is English on purpose, and no translation will come. */
      englishOnly: z.boolean(),
      /** The file a reader can correct on GitHub. */
      source: z.string().optional(),
    }),
  }),
  legal: defineCollection({
    loader: legal(),
    schema: z.object({ language: z.string(), title: z.string(), version: z.string(), untranslated: z.boolean() }),
  }),
};
