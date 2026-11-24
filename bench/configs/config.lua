-- The same aliases and history options as zshrc and config.fish. The functions are in pshrc.
psh.opt.history_size = 50000
psh.opt.ignore_dups = true

local aliases = {
    ls = 'ls --color=auto',
    ll = 'ls -lh',
    la = 'ls -lAh',
    l = 'ls -CF',
    ['..'] = 'cd ..',
    ['...'] = 'cd ../..',
    grep = 'grep --color=auto',
    df = 'df -h',
    du = 'du -h',
    gs = 'git status',
    gd = 'git diff',
    gl = 'git log --oneline',
    gc = 'git commit',
}
for name, text in pairs(aliases) do
    psh.alias(name, text)
end
