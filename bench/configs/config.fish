zoxide init fish | source
fzf --fish | source

alias ls='ls --color=auto'
alias ll='ls -lh'
alias la='ls -lAh'
alias l='ls -CF'
alias ..='cd ..'
alias ...='cd ../..'
alias grep='grep --color=auto'
alias df='df -h'
alias du='du -h'
alias gs='git status'
alias gd='git diff'
alias gl='git log --oneline'
alias gc='git commit'

function mkcd
    mkdir -p -- $argv[1]; and cd -- $argv[1]
end
function up
    set -l n 1
    test (count $argv) -gt 0; and set n $argv[1]
    while test $n -gt 0
        cd ..
        set n (math $n - 1)
    end
end
function path
    printf '%s\n' $PATH
end

function fish_prompt
    printf 'READY> '
end
