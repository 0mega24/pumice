p() { for a; do print -rn -- "$a ="; print -n -- "$a" | od -An -tx1; done }
p 'a\u00e9b' '\u41x' '\u00e9\u20ac' '\u4f60x' '\u00411' '\U0001F600' '\U41' '\U000000411'
p '\u' '\uzz' 'x\u0y' '\u0000z' '\U'
p '\M-a' '\Ma' '\M-A' '\M--a' '\M\-a' '\M-' 'x\M' '\M-?' '\M-\\' '\M-\\n' '\M-\n' '\M-\x41' '\M-\0101' '\M-\101' '\M-\1' '\M-é' '\M-ab' '\M-\q'
p '\C-a' '\Ca' '\C-A' '\C-?' '\C-\\x' '\C--' '\C- ' '\C-1' '\C-%' '\C-[' '\C-{' '\C-é' '\C-\n' '\C-\a' '\C-\e' '\C-\x41' '\C-\\' '\C-\q' '\C-ab' '\C-' 'x\C' '\C\C-a'
p '\M-\C-a' '\C-\M-a' '\M-\C-?' '\C-\M-?' '\M-\M-\C-a' '\C-\C-a' '\C-\M-\M-?' '\C-\M-\C-a'
p '\M-\u0041b' '\C-\u0041b' '\C-\M-\U41b' '\M-\cz' '\C-\cz'
