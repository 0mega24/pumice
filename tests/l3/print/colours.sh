TERM=xterm-256color
p() { for f; do print -rn -- "$f ="; print -nP -- "$f" | od -An -tx1; done }
p '%F{0}' '%F{7}' '%F{8}' '%F{15}' '%F{16}' '%F{123}x%f' '%F{255}' '%F{256}' '%F{999}' '%F{-1}' '%F{+12}' '%F{ 12}' '%F{010}' '%F{12abc}' '%K{8}%K{15}%K{16}'
p '%F{default}x' '%K{default}x' '%F{def}' '%F{d}'
p '%1Fx' '%1Kx' '%0F' '%9Fx' '%123Fx' '%256Fx' '%-1Fx' '%-0Fx' '%-Fx' '%-2K' '%2F{green}x' '%-1F{red}x' '%1fx' '%-3f%3k'
p '%F{nosuch}x' '%K{nosuch}x' '%F{RED}' '%F{Red}' '%F{r}' '%F{b}' '%F{bl}' '%F{bla}' '%F{gre}' '%F{blackx}' '%F{ red}' '%F{red }' '%F{red,bold}' '%F{abc12}' '%F{}x' '%F{é}' '%F{a}b}'
p '%Fx' '%Kx' '%F' '%F{red' '%F{red abc' '%F{12abc' '%F{redabc' '%1q%F{red}'
