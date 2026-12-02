-- The code of the plugin: one command. Put a folder like this in a git repository to share it.
psh.command("hello", function(args)
    print("hello, " .. (args[1] or "world"))
end, { desc = "say hello" })
