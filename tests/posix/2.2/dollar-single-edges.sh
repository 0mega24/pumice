# XCU 2.2.4 leaves these unspecified; dash decodes them as shown: control letters, short or bad hex
# and octal digits, unknown escapes.
printf '%s|' $'\ca' $'\c?' $'\c\\x' $'\c\q' $'\cab' | od -An -c
printf '%s|' $'\x4a\x4A' $'\xff' $'\x' $'\18' $'\7' $'\400' $'\777' | od -An -c
printf '%s|' $'\q' $'\8' $'\E' | od -An -c
