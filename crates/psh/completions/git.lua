-- `git -C dir` names the repository that the lists come from.
local function from(command)
    return psh.args.from("git ${FLAG:+-C \"$FLAG\"} " .. command, { "C" })
end
local branches = from(
    "for-each-ref --format='%(refname:short)%09%(contents:subject)' refs/heads refs/remotes"
)
local remotes = from("remote")
local stashes = from("stash list --format='%gd%x09%s'")

local all = { short = "a", long = "all", desc = "All" }
local force = { short = "f", long = "force", desc = "Force" }
local dry_run = { short = "n", long = "dry-run", desc = "Change nothing" }
local quiet = { short = "q", long = "quiet", desc = "Quiet" }
local message = { short = "m", long = "message", desc = "The message", arg = {}, files = false }
local patch = { short = "p", long = "patch", desc = "Choose the parts" }

local function leaf(desc, flags)
    return { desc = desc, files = false, flags = flags }
end

-- The steps of an operation that stopped.
local function steps(desc, flags)
    for _, name in ipairs({ "abort", "continue", "quit" }) do
        flags[#flags + 1] = { long = name, desc = "End an operation that stopped: " .. name }
    end
    return { desc = desc, args = branches, files = false, flags = flags }
end

return {
    files = false,
    flags = {
        { short = "C", desc = "Change the folder first", arg = {} },
        { short = "c", desc = "Set an option", arg = {}, files = false },
        { long = "git-dir", desc = "The repository", arg = {} },
        { long = "help", desc = "Show the help" },
        { long = "no-pager", desc = "Use no pager" },
        { long = "version", desc = "Show the version" },
        { long = "work-tree", desc = "The work tree", arg = {} },
    },
    subcommands = {
        add = { desc = "Add changes to the index", flags = { { short = "A", long = "all", desc = "All changes" }, patch, force, dry_run, { short = "u", long = "update", desc = "Tracked files only" } } },
        bisect = {
            desc = "Find the commit that broke something",
            files = false,
            subcommands = {
                bad = { desc = "Mark a bad commit", args = branches, files = false },
                good = { desc = "Mark a good commit", args = branches, files = false },
                reset = leaf("End the search"),
                skip = leaf("Skip this commit"),
                start = { desc = "Start the search", args = branches, files = false },
            },
        },
        blame = { desc = "Show who changed each line" },
        branch = { desc = "List, make or delete branches", args = branches, files = false, flags = { all, force, { short = "d", long = "delete", desc = "Delete a merged branch" }, { short = "D", desc = "Delete a branch" }, { short = "m", long = "move", desc = "Rename a branch" }, { short = "r", long = "remotes", desc = "Remote branches" } } },
        checkout = { desc = "Switch branches or restore files", args = branches, flags = { force, patch, quiet, { short = "b", desc = "Make a branch", arg = {}, files = false }, { long = "detach", desc = "Detach HEAD" } } },
        ["cherry-pick"] = steps("Apply commits", { { short = "x", desc = "Name the commit" } }),
        clean = { desc = "Remove untracked files", flags = { force, dry_run, { short = "d", desc = "Folders too" }, { short = "x", desc = "Ignored files too" } } },
        clone = { desc = "Clone a repository", flags = { quiet, { long = "depth", desc = "The number of commits", arg = {}, files = false }, { short = "b", long = "branch", desc = "The branch", arg = {}, files = false } } },
        commit = { desc = "Record changes", flags = { all, message, patch, quiet, { long = "amend", desc = "Replace the last commit" }, { long = "fixup", desc = "Fix a commit", arg = {}, files = false }, { long = "no-edit", desc = "Keep the message" }, { short = "n", long = "no-verify", desc = "Run no hooks" }, { short = "s", long = "signoff", desc = "Add a sign-off" } } },
        config = leaf("Read and set options", { { long = "global", desc = "The file of the user" }, { long = "local", desc = "The file of the repository" }, { short = "l", long = "list", desc = "List the options" } }),
        diff = { desc = "Show changes", args = branches, flags = { { long = "cached", desc = "The index" }, { long = "staged", desc = "The index" }, { long = "stat", desc = "Only the counts" }, { long = "name-only", desc = "Only the names" }, { long = "word-diff", desc = "By words" } } },
        fetch = { desc = "Download commits", args = remotes, files = false, flags = { all, { short = "p", long = "prune", desc = "Remove branches that are gone" }, { short = "t", long = "tags", desc = "All tags" } } },
        grep = { desc = "Search the files", flags = { { short = "i", desc = "Ignore the case" }, { short = "l", desc = "Only the names" }, { short = "n", desc = "Line numbers" } } },
        init = { desc = "Make a repository", flags = { { long = "bare", desc = "No work tree" }, { short = "b", long = "initial-branch", desc = "The first branch", arg = {}, files = false } } },
        log = { desc = "Show the commits", args = branches, flags = { all, patch, { long = "graph", desc = "Draw the branches" }, { long = "oneline", desc = "One line for each" }, { long = "stat", desc = "The counts" }, { short = "n", desc = "The number", arg = {}, files = false } } },
        merge = steps("Join branches", { quiet, message, { long = "ff-only", desc = "Only a fast-forward" }, { long = "no-ff", desc = "Always a merge commit" }, { long = "squash", desc = "One change, no commit" } }),
        mv = { desc = "Move a file", flags = { force, dry_run } },
        pull = { desc = "Download and join", args = remotes, files = false, flags = { { long = "ff-only", desc = "Only a fast-forward" }, { short = "r", long = "rebase", desc = "Rebase" } } },
        push = { desc = "Upload commits", args = remotes, files = false, flags = { all, dry_run, force, { long = "force-with-lease", desc = "Force when the remote did not move" }, { short = "d", long = "delete", desc = "Delete a branch" }, { short = "u", long = "set-upstream", desc = "Track the branch" }, { long = "tags", desc = "All tags" } } },
        rebase = steps("Move commits", { { short = "i", long = "interactive", desc = "Edit the list" }, { long = "autosquash", desc = "Join the fixups" }, { long = "onto", desc = "The new base", arg = branches, files = false } }),
        reflog = leaf("Show where HEAD was"),
        remote = {
            desc = "Manage the remotes",
            files = false,
            flags = { { short = "v", long = "verbose", desc = "Show the URLs" } },
            subcommands = {
                add = leaf("Add a remote"),
                prune = { desc = "Remove branches that are gone", args = remotes, files = false },
                remove = { desc = "Remove a remote", args = remotes, files = false },
                rename = { desc = "Rename a remote", args = remotes, files = false },
                ["set-url"] = { desc = "Change the URL", args = remotes, files = false },
                show = { desc = "Show a remote", args = remotes, files = false },
            },
        },
        reset = { desc = "Move HEAD or clear the index", args = branches, flags = { patch, quiet, { long = "hard", desc = "Reset the files too" }, { long = "mixed", desc = "Reset the index" }, { long = "soft", desc = "Move HEAD only" } } },
        restore = { desc = "Restore files", flags = { patch, { short = "S", long = "staged", desc = "The index" }, { short = "s", long = "source", desc = "From this commit", arg = branches, files = false } } },
        revert = steps("Undo commits", { { long = "no-edit", desc = "Keep the message" } }),
        rm = { desc = "Remove a file", flags = { force, dry_run, { short = "r", desc = "Folders too" }, { long = "cached", desc = "The index only" } } },
        show = { desc = "Show a commit", args = branches, flags = { { long = "stat", desc = "Only the counts" } } },
        stash = {
            desc = "Put changes away",
            files = false,
            subcommands = {
                apply = { desc = "Apply a stash", args = stashes, files = false },
                clear = leaf("Delete all"),
                drop = { desc = "Delete a stash", args = stashes, files = false },
                list = leaf("List the stashes"),
                pop = { desc = "Apply and delete a stash", args = stashes, files = false },
                push = { desc = "Make a stash", flags = { message, patch, { short = "u", long = "include-untracked", desc = "Untracked files too" } } },
                show = { desc = "Show a stash", args = stashes, files = false },
            },
        },
        status = { desc = "Show the changed files", flags = { { short = "s", long = "short", desc = "Short" }, { short = "b", long = "branch", desc = "The branch too" } } },
        submodule = leaf("Manage the submodules"),
        switch = { desc = "Switch branches", args = branches, files = false, flags = { force, { short = "c", long = "create", desc = "Make a branch", arg = {}, files = false }, { short = "d", long = "detach", desc = "Detach HEAD" } } },
        tag = leaf("List, make or delete tags", { all, force, message, { short = "d", long = "delete", desc = "Delete a tag" }, { short = "l", long = "list", desc = "List the tags" } }),
        worktree = { desc = "Manage the work trees", files = false, subcommands = { add = { desc = "Add a work tree" }, list = leaf("List the work trees"), prune = leaf("Forget work trees that are gone"), remove = { desc = "Remove a work tree" } } },
    },
}
