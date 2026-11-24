local release = { short = "r", long = "release", desc = "Use the release profile" }
local package = { short = "p", long = "package", desc = "The package", arg = {}, files = false }
local workspace = { long = "workspace", desc = "All packages of the workspace" }
local all_targets = { long = "all-targets", desc = "All targets" }
local features = { short = "F", long = "features", desc = "Features to turn on", arg = {}, files = false }
local all_features = { long = "all-features", desc = "Turn on all features" }
local no_default = { long = "no-default-features", desc = "Turn off the default features" }
local locked = { long = "locked", desc = "Cargo.lock must not change" }
local target = { long = "target", desc = "Build for this target", arg = {}, files = false }

local function build(desc, files)
    return {
        desc = desc,
        files = files or false,
        flags = { release, package, workspace, all_targets, features, all_features, no_default, locked, target },
    }
end

return {
    files = false,
    flags = {
        { short = "V", long = "version", desc = "Show the version" },
        { short = "q", long = "quiet", desc = "Print no messages" },
        { short = "v", long = "verbose", desc = "Verbose" },
        { long = "list", desc = "List the commands" },
    },
    subcommands = {
        add = { desc = "Add a dependency", files = false, flags = { package, features, { long = "dev", desc = "A development dependency" } } },
        bench = build("Run the benchmarks"),
        build = build("Compile the package"),
        check = build("Find errors, compile no binary"),
        clean = { desc = "Remove the build output", files = false, flags = { release, package } },
        clippy = build("Run the lints"),
        doc = build("Build the documentation"),
        fetch = { desc = "Download the dependencies", files = false, flags = { locked } },
        fix = build("Apply the fixes of the compiler"),
        fmt = { desc = "Format the code", files = false, flags = { { long = "all", desc = "All packages" }, { long = "check", desc = "Only check" } } },
        init = { desc = "Make a package in a folder" },
        install = { desc = "Install a binary", files = false, flags = { locked, { long = "path", desc = "From this folder", arg = {} } } },
        metadata = { desc = "Print the metadata", files = false },
        new = { desc = "Make a package", files = false },
        nextest = { desc = "Run the tests with nextest", files = false, subcommands = { run = build("Run the tests"), list = build("List the tests") } },
        publish = { desc = "Upload the package", files = false, flags = { package, { long = "dry-run", desc = "Upload nothing" } } },
        remove = { desc = "Remove a dependency", files = false, flags = { package } },
        run = build("Run a binary", true),
        search = { desc = "Search the registry", files = false },
        test = build("Run the tests"),
        tree = { desc = "Show the dependencies", files = false, flags = { package, workspace } },
        uninstall = { desc = "Remove a binary", files = false },
        update = { desc = "Update Cargo.lock", files = false, flags = { package } },
    },
}
