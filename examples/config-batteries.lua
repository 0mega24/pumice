-- The built-in integrations. Each one turns on only when its program is on PATH.
-- Copy the lines you want into ~/.config/pumice/config.lua.

psh.use("starship") -- the prompt
psh.use("zoxide")   -- `z` and `zi` jump to folders you used
psh.use("fzf")      -- Ctrl-R history, Ctrl-T files, Alt-C folders
psh.use("atuin")    -- shared history and Ctrl-R (the last one of fzf and atuin wins)
psh.use("direnv")   -- loads .envrc when you enter a folder

-- A plugin is a git repository of Lua files, or a folder (see examples/plugin).
-- psh.plugin("github.com/owner/repo", { tag = "v1.2" })
