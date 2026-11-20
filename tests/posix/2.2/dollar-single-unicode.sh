# XCU 2.2.4 leaves \u and \U unspecified; dash decodes them to UTF-8 (up to 4 and 8 hex digits).
printf '%s|' $'é' $'\u41' $'\u0e9x' $'\U0001F600' $'\U41' | od -An -c
