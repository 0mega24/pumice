# 0158: the book as public, production docs: style, structure, prune (docs-style)

## Goal

The mdBook in `docs/book/` becomes the public docs site of pumice, in the class of the nushell book: a reader who
has never heard of pumice installs it, sees what it does, and finds every answer. Three parts:

1. **Style.** A custom theme: `docs/book/theme/` with `additional-css` (and `additional-js` only if needed) in
   `book.toml`. Colors from the README banner and demo palette (`docs/assets/banner.svg`, `docs/demo/mockups.py`),
   for the light and dark themes of mdBook. Good typography and spacing, code blocks that read well, tables with
   clear borders, callouts for notes and warnings. A system font stack or fonts in the repo; no request to a font
   CDN. No gradients or decorative patterns, no emoji.
2. **Landing page.** `introduction.md` becomes a landing page: the banner, a one-line pitch, a short demo
   (`docs/demo/*.gif`, copied or referenced into the book), feature cards (interactive, scripts, bash and zsh
   habits, `|>` data, agent mode, restricted) that link to their chapters, and "Install in one line".
3. **Structure and prune.** A new `SUMMARY.md` layout for the full site. Keep the generated block between
   `<!-- docs:begin -->` and `<!-- docs:end -->` exactly as it is (`make docs` writes it). Reserve places for the
   chapters that come in other slices: "Batteries included" (integrations, completions, themes) and "Cookbook".
   Add each as a short stub page with one sentence so that the links work.
   Prune every part that is about development or one person's setup, and rewrite it for a public user:
   decision numbers and `spec/decisions` links, process words, milestone or roadmap talk, personal process lists
   (for example the `ps` table in `data.md` that shows `java` and `claude`: use neutral sample data), anything
   that says "you build pumice to try it" when a release exists.

## Constraints

- Tone: lively and demo-driven, not a spec. Each chapter opens with what the reader gets and an example.
  Short sentences. Code-block lines at 80 columns or less.
- Do not change facts. Each example you keep or add must work with `psh` at this commit; check it.
- Do not edit `docs/book/src/reference/*` (generated) or `crates/`.
- The Lua blocks of `config/lua.md` and `config/plugins.md` are run by `the_book_lua_reference_stays_valid` in
  `crates/psh/tests/cli.rs`: keep them valid.
- No new tool in the flake: plain mdBook features and CSS.
- `make book` builds with no warning. `make quick` passes.

Budget: about 600 lines of docs and CSS. Over it: stop and say why.

## Your role

One worker on dev-02, topic `docs-style`. The rules for every worker: [`_worker.md`](_worker.md). The gate for
this slice is docs-only: `make quick`, `make book`, and
`nix develop -c cargo nextest run -p psh --test cli the_book_lua_reference_stays_valid --features test-hooks`.
No `make check` and no `nix build`.

## Done when

- `make book` gives the new landing page, theme and structure; the report lists each pruned part (file and what it
  said); the gate passes; the branch is pushed.
