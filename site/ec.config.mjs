// The code blocks in the pumice colors (docs/colors.md): the same slots as psh's own highlighting.
import { readFileSync } from 'node:fs';
import { defineEcConfig, ExpressiveCodeTheme } from '@astrojs/starlight/expressive-code';

const load = (name) =>
	ExpressiveCodeTheme.fromJSONString(readFileSync(new URL(`./src/code-themes/${name}.json`, import.meta.url), 'utf8'));

export default defineEcConfig({
	themes: [load('pumice-dark'), load('pumice-light')],
	useStarlightUiThemeColors: true,
	styleOverrides: { borderRadius: '6px' },
});
