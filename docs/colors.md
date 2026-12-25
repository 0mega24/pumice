# Colors

The colors of pumice in one place: the banner, the README and book recordings, the docs site in dark and light,
its code blocks, and the mockups. Change a color here first, then in the files under [Where they live](#where-they-live).

## The palette

Night ink, a banner blue and a warm amber. The terminal of every recording uses these 16 colors. They come
from the author's Ghostty config, so the slots do not hold their usual hues: the "red" slot is a gray green.

| Slot | Hex | Slot | Hex |
|---|---|---|---|
| background | `#141126` | foreground, cursor | `#e4dfe9` |
| black | `#386b92` | bright black | `#5589b1` |
| red | `#747b74` | bright red | `#929992` |
| green | `#948c75` | bright green | `#b3ab92` |
| yellow | `#a37d5a` | bright yellow | `#c39b77` |
| blue | `#529cbe` | bright blue | `#72bbdf` |
| magenta | `#68949d` | bright magenta | `#87b3bc` |
| cyan | `#73b2c9` | bright cyan | `#92d2ea` |
| white | `#ca9561` | bright white | `#ebb580` |
| selection | `#5589b1` | | |

The banner (`docs/assets/banner.svg`) and the favicon (`site/public/favicon.svg`) are the blue `#529cbe`.

## What psh draws with them

psh highlights with terminal slots, not fixed colors, so each user's terminal theme decides the look. In the
recordings that gives:

| psh style | SGR | Slot | In the recordings |
|---|---|---|---|
| `command` | `32` | green | `#948c75` |
| `unknown` | `31` | red | `#747b74` |
| `keyword` | `34` | blue | `#529cbe` |
| `string` | `33` | yellow | `#a37d5a` |
| `variable` | `36` | cyan | `#73b2c9` |
| `operator` | `35` | magenta | `#68949d` |
| `comment` | `90` | bright black | `#5589b1` |
| `error` | `31;4` | red, underlined | `#747b74` |
| `suggestion` | `2` | dim foreground | |
| `table_header` | `1;35` | bold magenta | `#68949d` |
| `table_number`, `table_bool` | `36` | cyan | `#73b2c9` |
| `table_border`, `table_index` | `2` | dim foreground | |

The defaults are in `crates/psh-editor/src/screen.rs`. A user changes them with `psh.theme` and the table styles
with `psh.table`: see the guide [Build your prompt](book/src/guides/prompt.md) and
[Tables](book/src/config/lua.md#tables).

## The prompt of the recordings

The README demos and the feature demos show the folder in bold bright blue, then `$` in bold bright white
(amber in this palette):

| Shell | Prompt |
|---|---|
| bash (the dev shell's bash has no readline, so no `\[ \]`) | `PS1='\e[1;94m\W \e[1;97m$\e[0m '` |
| psh (zsh escapes) | `PS1='%B%F{12}%c %F{15}$%f%b '` |

A demo of `psh.prompt` removes `~/.pshrc` first, because a `PS1` set there takes the prompt back.

## The docs site

`site/src/styles/theme.css` maps the palette onto Starlight. Dark is the terminal itself; light is the same hues
as dark ink on warm paper.

| Role | Dark | Light |
|---|---|---|
| Background | `#141126` | `#fbfaf8` |
| Sidebar, top bar | `#0f0d1d` | `#f1eeea` |
| Body text | `#e4dfe9` | `#26223a` |
| Headings | `#f2eff6` | `#1a172b` |
| Muted text | `#a9a3bd` | `#4a4560` |
| Borders | `#3a3558` | `#d3cdc4` |
| Accent, links | `#529cbe`, text `#72bbdf` | `#2a6f95` |
| Inline code | `#ebb580` on `#211d3b` | `#8a4f17` on `#f1eeea` |
| Note aside | `#5589b1` | `#529cbe` |
| Tip aside | `#68949d` | `#4f7c85` |
| Caution aside | `#ca9561` | `#a8641c` |
| Danger aside | `#c46b7e` | `#a3475b` |

The fonts are the system fonts; the site asks no other host for anything.

### Code blocks

`site/src/code-themes/pumice-{dark,light}.json` give the code blocks the same mapping as psh's highlighting, so a
`sh` block on a page reads like the recording above it. `site/ec.config.mjs` loads them.

| Token | Like psh's | Dark (on `#141126`) | Light (on `#f5f3ef`) |
|---|---|---|---|
| Text | | `#e4dfe9` 14:1 | `#26223a` 14:1 |
| Command, function | `command` | `#948c75` 5.5:1 | `#5f5a3f` 6.3:1 |
| Keyword | `keyword` | `#529cbe` 6.0:1 | `#2a6f95` 5.0:1 |
| String | `string` | `#a37d5a` 5.0:1 | `#8a4f17` 5.9:1 |
| Variable, key | `variable` | `#73b2c9` 7.9:1 | `#1f6b85` 5.4:1 |
| Operator | `operator` | `#68949d` 5.5:1 | `#3f6a72` 5.8:1 |
| Comment | `comment` | `#5589b1` 4.9:1 | `#6b6584` 5.0:1 |
| Number | | `#72bbdf` 8.7:1 | `#1d5676` 7.2:1 |
| Constant, escape | | `#ebb580` 10.1:1 | `#8f5414` 5.6:1 |

## Rules

- Text reaches 4.5:1 against its background (WCAG AA), in dark and in light. The tables above give the ratio of
  each code color; check a new color the same way.
- A recording always uses the dark terminal, in light mode too: it is a picture of a terminal.
- No color name or hex outside this list without adding it here.

## Where they live

| File | What |
|---|---|
| `docs/assets/banner.svg`, `site/public/favicon.svg` | The blue of the logo |
| `docs/demo/*.tape`, `docs/demo/features/_setup.tape` | The terminal palette (`Set Theme`) and the prompts |
| `docs/demo/mockups.py` | The palette of the mockup pictures |
| `site/src/styles/theme.css` | The site in dark and light |
| `site/src/code-themes/*.json`, `site/ec.config.mjs` | The code blocks |
