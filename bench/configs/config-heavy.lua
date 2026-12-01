-- Added to config.lua for the "psh heavy" first prompt: integrations, local plugins, abbreviations
-- and completion specs.
psh.use("starship")
psh.use("zoxide")
psh.use("fzf")

-- first-prompt.py makes these repositories and installs them with `plugin add`.
for _, name in ipairs({ "marks", "notes", "venv", "timer", "serve" }) do
    psh.plugin("file://" .. psh.var.HOME .. "/src/" .. name)
end

psh.abbr("g", "git")
psh.abbr("ga", "git add")
psh.abbr("gaa", "git add --all")
psh.abbr("gb", "git branch")
psh.abbr("gco", "git checkout")
psh.abbr("gsw", "git switch")
psh.abbr("gcm", "git commit -m")
psh.abbr("gca", "git commit --amend")
psh.abbr("gp", "git push")
psh.abbr("gpl", "git pull")
psh.abbr("gf", "git fetch")
psh.abbr("grb", "git rebase")
psh.abbr("gst", "git stash")
psh.abbr("glg", "git log --graph")
psh.abbr("dk", "docker")
psh.abbr("dkc", "docker compose")
psh.abbr("dkp", "docker ps")
psh.abbr("k", "kubectl")
psh.abbr("kg", "kubectl get")
psh.abbr("kd", "kubectl describe")
psh.abbr("kl", "kubectl logs -f")
psh.abbr("cb", "cargo build")
psh.abbr("ct", "cargo nextest run")
psh.abbr("cc", "cargo clippy")
psh.abbr("nb", "nix build")
psh.abbr("ndev", "nix develop")
psh.abbr("nf", "nix flake")
psh.abbr("m", "make")
psh.abbr("mc", "make check")
psh.abbr("ssr", "ssh -A")

psh.complete("docker", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["run"] = { desc = "docker run" },
        ["ps"] = { desc = "docker ps" },
        ["build"] = { desc = "docker build" },
        ["pull"] = { desc = "docker pull" },
        ["push"] = { desc = "docker push" },
        ["logs"] = { desc = "docker logs" },
        ["exec"] = { desc = "docker exec" },
        ["stop"] = { desc = "docker stop" },
    },
})

psh.complete("kubectl", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["get"] = { desc = "kubectl get" },
        ["describe"] = { desc = "kubectl describe" },
        ["apply"] = { desc = "kubectl apply" },
        ["delete"] = { desc = "kubectl delete" },
        ["logs"] = { desc = "kubectl logs" },
        ["exec"] = { desc = "kubectl exec" },
        ["scale"] = { desc = "kubectl scale" },
        ["rollout"] = { desc = "kubectl rollout" },
    },
})

psh.complete("nix", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["build"] = { desc = "nix build" },
        ["develop"] = { desc = "nix develop" },
        ["flake"] = { desc = "nix flake" },
        ["run"] = { desc = "nix run" },
        ["shell"] = { desc = "nix shell" },
        ["search"] = { desc = "nix search" },
        ["profile"] = { desc = "nix profile" },
        ["log"] = { desc = "nix log" },
    },
})

psh.complete("systemctl", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["start"] = { desc = "systemctl start" },
        ["stop"] = { desc = "systemctl stop" },
        ["restart"] = { desc = "systemctl restart" },
        ["status"] = { desc = "systemctl status" },
        ["enable"] = { desc = "systemctl enable" },
        ["disable"] = { desc = "systemctl disable" },
        ["list-units"] = { desc = "systemctl list-units" },
        ["cat"] = { desc = "systemctl cat" },
    },
})

psh.complete("npm", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["install"] = { desc = "npm install" },
        ["run"] = { desc = "npm run" },
        ["test"] = { desc = "npm test" },
        ["publish"] = { desc = "npm publish" },
        ["ci"] = { desc = "npm ci" },
        ["update"] = { desc = "npm update" },
        ["ls"] = { desc = "npm ls" },
        ["audit"] = { desc = "npm audit" },
    },
})

psh.complete("go", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["build"] = { desc = "go build" },
        ["test"] = { desc = "go test" },
        ["run"] = { desc = "go run" },
        ["mod"] = { desc = "go mod" },
        ["fmt"] = { desc = "go fmt" },
        ["vet"] = { desc = "go vet" },
        ["get"] = { desc = "go get" },
        ["install"] = { desc = "go install" },
    },
})

psh.complete("rustup", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["show"] = { desc = "rustup show" },
        ["update"] = { desc = "rustup update" },
        ["default"] = { desc = "rustup default" },
        ["toolchain"] = { desc = "rustup toolchain" },
        ["target"] = { desc = "rustup target" },
        ["component"] = { desc = "rustup component" },
        ["override"] = { desc = "rustup override" },
        ["doc"] = { desc = "rustup doc" },
    },
})

psh.complete("gh", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["pr"] = { desc = "gh pr" },
        ["issue"] = { desc = "gh issue" },
        ["repo"] = { desc = "gh repo" },
        ["run"] = { desc = "gh run" },
        ["release"] = { desc = "gh release" },
        ["auth"] = { desc = "gh auth" },
        ["api"] = { desc = "gh api" },
        ["gist"] = { desc = "gh gist" },
    },
})

psh.complete("tdm", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["new"] = { desc = "tdm new" },
        ["delete"] = { desc = "tdm delete" },
        ["status"] = { desc = "tdm status" },
        ["path"] = { desc = "tdm path" },
        ["list"] = { desc = "tdm list" },
        ["run"] = { desc = "tdm run" },
        ["sync"] = { desc = "tdm sync" },
        ["prune"] = { desc = "tdm prune" },
    },
})

psh.complete("bd", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["ready"] = { desc = "bd ready" },
        ["show"] = { desc = "bd show" },
        ["create"] = { desc = "bd create" },
        ["update"] = { desc = "bd update" },
        ["close"] = { desc = "bd close" },
        ["sync"] = { desc = "bd sync" },
        ["list"] = { desc = "bd list" },
        ["dep"] = { desc = "bd dep" },
    },
})

psh.complete("sv", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["up"] = { desc = "sv up" },
        ["down"] = { desc = "sv down" },
        ["status"] = { desc = "sv status" },
        ["restart"] = { desc = "sv restart" },
        ["once"] = { desc = "sv once" },
        ["pause"] = { desc = "sv pause" },
        ["cont"] = { desc = "sv cont" },
        ["term"] = { desc = "sv term" },
    },
})

psh.complete("ip", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["address"] = { desc = "ip address" },
        ["link"] = { desc = "ip link" },
        ["route"] = { desc = "ip route" },
        ["neigh"] = { desc = "ip neigh" },
        ["rule"] = { desc = "ip rule" },
        ["netns"] = { desc = "ip netns" },
        ["monitor"] = { desc = "ip monitor" },
        ["tunnel"] = { desc = "ip tunnel" },
    },
})

psh.complete("tmux", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["new"] = { desc = "tmux new" },
        ["attach"] = { desc = "tmux attach" },
        ["ls"] = { desc = "tmux ls" },
        ["kill-session"] = { desc = "tmux kill-session" },
        ["split-window"] = { desc = "tmux split-window" },
        ["send-keys"] = { desc = "tmux send-keys" },
        ["rename"] = { desc = "tmux rename" },
        ["detach"] = { desc = "tmux detach" },
    },
})

psh.complete("rsync", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["push"] = { desc = "rsync push" },
        ["pull"] = { desc = "rsync pull" },
        ["mirror"] = { desc = "rsync mirror" },
        ["backup"] = { desc = "rsync backup" },
        ["verify"] = { desc = "rsync verify" },
        ["list"] = { desc = "rsync list" },
        ["resume"] = { desc = "rsync resume" },
        ["dry"] = { desc = "rsync dry" },
    },
})

psh.complete("zfs", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["list"] = { desc = "zfs list" },
        ["get"] = { desc = "zfs get" },
        ["set"] = { desc = "zfs set" },
        ["snapshot"] = { desc = "zfs snapshot" },
        ["rollback"] = { desc = "zfs rollback" },
        ["send"] = { desc = "zfs send" },
        ["receive"] = { desc = "zfs receive" },
        ["destroy"] = { desc = "zfs destroy" },
    },
})

psh.complete("wg", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["show"] = { desc = "wg show" },
        ["set"] = { desc = "wg set" },
        ["setconf"] = { desc = "wg setconf" },
        ["addconf"] = { desc = "wg addconf" },
        ["syncconf"] = { desc = "wg syncconf" },
        ["genkey"] = { desc = "wg genkey" },
        ["genpsk"] = { desc = "wg genpsk" },
        ["pubkey"] = { desc = "wg pubkey" },
    },
})

psh.complete("restic", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["init"] = { desc = "restic init" },
        ["backup"] = { desc = "restic backup" },
        ["restore"] = { desc = "restic restore" },
        ["snapshots"] = { desc = "restic snapshots" },
        ["forget"] = { desc = "restic forget" },
        ["prune"] = { desc = "restic prune" },
        ["check"] = { desc = "restic check" },
        ["mount"] = { desc = "restic mount" },
    },
})

psh.complete("just", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["list"] = { desc = "just list" },
        ["show"] = { desc = "just show" },
        ["choose"] = { desc = "just choose" },
        ["evaluate"] = { desc = "just evaluate" },
        ["fmt"] = { desc = "just fmt" },
        ["dump"] = { desc = "just dump" },
        ["summary"] = { desc = "just summary" },
        ["edit"] = { desc = "just edit" },
    },
})

psh.complete("terraform", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["init"] = { desc = "terraform init" },
        ["plan"] = { desc = "terraform plan" },
        ["apply"] = { desc = "terraform apply" },
        ["destroy"] = { desc = "terraform destroy" },
        ["validate"] = { desc = "terraform validate" },
        ["output"] = { desc = "terraform output" },
        ["state"] = { desc = "terraform state" },
        ["import"] = { desc = "terraform import" },
    },
})

psh.complete("podman", {
    flags = {
        { short = "h", long = "help", desc = "Show the help" },
        { short = "v", long = "verbose", desc = "Print more" },
        { long = "config", desc = "Read this file", arg = {} },
    },
    subcommands = {
        ["run"] = { desc = "podman run" },
        ["ps"] = { desc = "podman ps" },
        ["build"] = { desc = "podman build" },
        ["pull"] = { desc = "podman pull" },
        ["push"] = { desc = "podman push" },
        ["logs"] = { desc = "podman logs" },
        ["exec"] = { desc = "podman exec" },
        ["stop"] = { desc = "podman stop" },
    },
})
