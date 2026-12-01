import { defineConfig } from 'astro/config';

export default defineConfig({
  output: 'static',
  site: 'https://arkk.dev',
  base: process.env.BASE_PATH || '/',
  build: {
    inlineStylesheets: 'auto',
  },
});
