import { defineConfig } from 'astro/config';

export default defineConfig({
	site: 'https://lets-haggle.com',
	output: 'static',
	build: {
		inlineStylesheets: 'always'
	}
});
