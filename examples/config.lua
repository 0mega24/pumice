-- Starter config for psh. Put it at ~/.config/pumice/config.lua (`psh --init-config` does this).
-- Every line here is optional: delete what you do not want. Errors never stop the shell.

-- Editor: "emacs" (default) or "vi".
psh.editor { mode = "emacs" }

-- Keys: an action name, or a function that gets the line and the cursor and gives both back.
psh.bind("ctrl-o", "UnixLineDiscard")

-- Colors: SGR sequences. The names are command, unknown, keyword, string, variable, comment, suggestion, ...
psh.theme { suggestion = "\27[90m" }

-- An abbreviation expands when you type a space after it.
psh.abbr("gco", "git checkout")
psh.abbr("gst", "git status")

-- A hook: tell me when a command took more than 10 seconds.
psh.hook("post_exec", function(_, _, seconds)
    if seconds > 10 then
        io.stderr:write(string.format("took %.0f s\n", seconds))
    end
end)

-- Tables of the |> pipeline (only in the -full build). "heavy" is one of the border styles.
if psh.table then
    psh.table { border = "heavy" }
end

-- More: starship, zoxide, fzf, atuin and direnv are in config-batteries.lua.
-- Copy the lines you want here. They need the program on PATH and do nothing without it.
-- On a package install the file is in /usr/share/pumice/examples/.
