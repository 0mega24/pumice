-- The prompt is `oh-my-posh print`, in async segments so that a slow oh-my-posh never holds a key.
-- `--shell=generic` gives plain ANSI: bash and zsh wrap it in their own prompt escapes, which psh does not read.
local took = 0
psh.hook("post_exec", function(_, _, seconds)
    took = math.floor(seconds * 1000)
end)

local function segment(kind, placeholder)
    return {
        placeholder = placeholder,
        async = function(status, jobs, columns)
            return {
                "oh-my-posh", "print", kind, "--shell=generic", "--status=" .. status,
                "--execution-time=" .. took, "--job-count=" .. jobs, "--terminal-width=" .. columns,
                "--pwd=" .. psh.var.PWD,
            }
        end,
        render = function(out, code)
            return code == 0 and out or placeholder
        end,
    }
end

psh.prompt { left = segment("primary", "$ "), right = segment("right", "") }
