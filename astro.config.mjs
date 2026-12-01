import { defineConfig } from 'astro/config';

export default defineConfig({
  output: 'static',
  site: process.env.SITE_URL || 'https://www.arkk.dev',
  base: process.env.BASE_PATH || '/',
  build: {
    inlineStylesheets: 'auto',
  },
});
