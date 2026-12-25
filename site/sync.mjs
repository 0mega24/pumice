// Copies the book pages (docs/book/src) into Starlight's content folder. docs/book/src stays the one
// source: this adds the front matter Starlight needs (the title, from the first "# " line), turns links
// between .md files into site links and GitHub callouts into asides, and copies the pictures.
// introduction.md, which has its own front matter, becomes the start page. Usage: node sync.mjs, from
// the site folder.
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, posix, relative } from 'node:path';
import { base } from './address.mjs';

const root = join(import.meta.dirname, '../docs/book/src');
const out = join(import.meta.dirname, 'src/content/docs');

// Source file (from docs/book/src) -> page slug, which is its URL path.
const pages = new Map(
	readdirSync(root, { recursive: true })
		.filter((f) => f.endsWith('.md'))
		.map((f) => [f, f === 'introduction.md' ? '' : f.slice(0, -3).replace(/(^|\/)index$/, '')]),
);

// A link from one page to another .md file becomes a link to that page on the site. A link to a file
// that is not a page fails here; the links validator checks the anchors, and only of absolute links.
const link = (from, target) => {
	const [path, hash] = target.split('#');
	const slug = pages.get(posix.normalize(posix.join(posix.dirname(from), path)));
	if (slug === undefined) throw new Error(`${from}: link to ${target}, which is not a page`);
	return `${base}/${slug ? `${slug}/` : ''}${hash ? `#${hash}` : ''}`;
};

// "> [!NOTE]" and the quoted lines after it become a Starlight aside.
const asides = { NOTE: 'note', TIP: 'tip', IMPORTANT: 'note', WARNING: 'caution', CAUTION: 'danger' };
const callouts = (text) =>
	text.replace(
		/^> \[!(\w+)\]\n((?:>.*\n?)*)/gm,
		(_, kind, body) => `:::${asides[kind]}\n${body.replace(/^> ?/gm, '').trimEnd()}\n:::\n`,
	);

rmSync(out, { recursive: true, force: true });
for (const [src, slug] of pages) {
	let text = readFileSync(join(root, src), 'utf8');
	if (!text.startsWith('---\n')) {
		const m = text.match(/^# (.+)\n/m);
		if (!m) throw new Error(`${src}: no "# title" line`);
		text = `---\ntitle: ${JSON.stringify(m[1])}\n---\n\n${text.slice(m.index + m[0].length).trimStart()}`;
	}
	text = callouts(text).replace(
		/(\]\(|href=")(?!https?:|#|\/)([^)"\s]+\.md(?:#[^)"\s]*)?)/g,
		(_, open, target) => open + link(src, target),
	);
	const file = join(out, slug === '' ? 'index.md' : src);
	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(file, text);
}
cpSync(join(root, 'img'), join(out, 'img'), { recursive: true, dereference: true });
console.log(`synced ${pages.size} pages to ${relative(process.cwd(), out)}`);
