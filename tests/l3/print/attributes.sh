TERM=xterm-256color
p() { for f; do print -rn -- "$f ="; print -nP -- "$f" | od -An -tx1; done }
p '%F{red}x%b' '%B%F{red}x%b' '%K{blue}%F{208}%Bx%b' '%U%Bx%b' '%S%Bx%b' '%S%U%F{red}%K{blue}%B|%b'
p '%U%F{red}|%u' '%B%F{red}|%u' '%B%U|%s' '%B%S%F{red}|%s' '%U%S%F{red}|%u' '%B%U|%u' '%B%S|%U|%b' '%F{red}%K{blue}|%S|%s'
p '%F{red}%f%B|%b' '%K{red}%k%U%B|%b' '%F{red}%F{default}%B' '%F{red}%F{256}%B' '%F{nosuch}%B' '%F{red}%-1F%B' '%B%b%U' '%U%u%B' '%B|%F{red}|%U'
