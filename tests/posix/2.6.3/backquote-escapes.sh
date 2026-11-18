# XCU 2.6.3: in backquotes, a backslash before $, a backquote or a backslash is removed.
x=ab
echo `echo \$x` `echo "$x"`
echo `echo \\\\` `echo a\`echo b\``
echo "`echo \"q\"`" "`echo \$x`"
