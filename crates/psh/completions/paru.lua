-- The operations and packages of pacman. No AUR names: they need the network.
return {
    wraps = "pacman",
    flags = {
        { long = "aur", desc = "Only the AUR" },
        { long = "repo", desc = "Only the repositories" },
        { short = "G", long = "getpkgbuild", desc = "Get the PKGBUILD of a package" },
        { short = "c", long = "clean", desc = "Clean the cache" },
    },
}
