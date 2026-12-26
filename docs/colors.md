# Colors

The colors of pumice in one place: the banner, the recordings of the README and the docs, and the mockups. Change a color here first, then in the files under [Where they live](#where-they-live).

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

The banner (`docs/assets/banner.svg`) is the blue `#529cbe`.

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
with `psh.table`: see the guide [Build your prompt](guides/prompt.md) and
[Tables](config/lua.md#tables).

## The prompt of the recordings

The README demos and the feature demos show the folder in bold bright blue, then `$` in bold bright white
(amber in this palette):

| Shell | Prompt |
|---|---|
| bash (the dev shell's bash has no readline, so no `\[ \]`) | `PS1='\e[1;94m\W \e[1;97m$\e[0m '` |
| psh (zsh escapes) | `PS1='%B%F{12}%c %F{15}$%f%b '` |

A demo of `psh.prompt` removes `~/.pshrc` first, because a `PS1` set there takes the prompt back.

## Rules

- A recording always uses the dark terminal, also on a light page: it is a picture of a terminal.
- No color name or hex outside this list without adding it here.

## Where they live

| File | What |
|---|---|
| `docs/assets/banner.svg` | The blue of the logo |
| `docs/demo/*.tape`, `docs/demo/features/_setup.tape` | The terminal palette (`Set Theme`) and the prompts |
| `docs/demo/mockups.py` | The palette of the mockup pictures |
