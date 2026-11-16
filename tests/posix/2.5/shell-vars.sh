# XCU 2.5.3: IFS has a default value of blank, tab, newline.
printf '%s' "$IFS" | od -An -c | tr -s ' '
