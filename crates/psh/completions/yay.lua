-- The operations and packages of pacman. No AUR names: they need the network.
return {
    wraps = "pacman",
    flags = {
        { short = "G", long = "getpkgbuild", desc = "Get the PKGBUILD of a package" },
        { short = "Y", long = "yay", desc = "The yay settings" },
        { short = "P", long = "show", desc = "Show the yay state" },
    },
}
