print 'a\tb\x41\0101'
print 'a\e[0mb' | od -c | head -1
print 'one\ctwo'; echo
