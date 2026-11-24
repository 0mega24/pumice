-- The prompt is `starship prompt`, in async segments so that a slow starship never holds a key.
psh.env.STARSHIP_SHELL = "psh"

local took = 0
psh.hook("post_exec", function(_, _, seconds)
    took = math.floor(seconds * 1000)
end)

local function segment(side, placeholder)
    return {
        placeholder = placeholder,
        async = function(status, jobs, columns)
            local argv = { "starship", "prompt", side }
            return table.move({
                "--status=" .. status, "--cmd-duration=" .. took, "--jobs=" .. jobs,
                "--terminal-width=" .. columns,
            }, 1, 4, #argv + 1, argv)
        end,
        render = function(out, code)
            return code == 0 and out or placeholder
        end,
    }
end

psh.prompt { left = segment(nil, "$ "), right = segment("--right", "") }
