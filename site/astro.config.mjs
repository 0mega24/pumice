// @ts-check
// The pumice docs site. The pages come from ../docs/book/src through sync.mjs; the sidebar order
// is here, and the command reference part comes from its folder, which `make docs` writes.
import { defineConfig, passthroughImageService } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightLinksValidator from 'starlight-links-validator';
import { base, site } from './address.mjs';

export default defineConfig({
	site,
	base,
	// sharp cannot be fetched in the Nix build, and the pictures are already small.
	image: { service: passthroughImageService() },
	integrations: [
		starlight({
			title: 'pumice',
			description: 'A POSIX shell you can live in.',
			// The banner holds the name as paths, so it replaces the title text.
			logo: { src: '../docs/assets/banner.svg', replacesTitle: true },
			favicon: '/favicon.svg',
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/0mega24/pumice' }],
			lastUpdated: false,
			customCss: ['./src/styles/theme.css'],
			pagination: true,
			// An unknown page or anchor fails the build. sync.mjs writes absolute links; the hero
			// buttons are relative.
			plugins: [starlightLinksValidator({ errorOnRelativeLinks: false })],
			sidebar: [
				{ label: 'pumice', slug: 'index' },
				{ label: 'Start here', items: ['install', 'getting-started', 'features', 'modes'] },
				{
					label: 'The shell',
					items: [
						'interactive',
						'scripting',
						{
							label: 'Batteries included',
							items: [
								{ label: 'Overview', slug: 'batteries' },
								'batteries/integrations',
								'batteries/completions',
								'batteries/prompt-and-tables',
								'batteries/examples',
							],
						},
					],
				},
				{ label: 'Make it yours', items: ['config/lua', 'config/plugins'] },
				{
					label: 'Make your own',
					items: ['guides/prompt', 'guides/hooks', 'guides/completions', 'guides/data-commands', 'guides/plugins'],
				},
				{ label: 'Go further', items: ['data', 'agent', 'restricted', 'ipc', 'cookbook'] },
				{ label: 'Commands', collapsed: true, items: [{ autogenerate: { directory: 'reference' } }] },
			],
		}),
	],
});
