# The float conversions of `printf`, as bash and zsh give them (0039).
for f in %f %F %e %E %g %G; do
    printf "[$f]" 0 2.5 -2.5 100000 1000000 1e-4 1e-5 123456789 0.000123456 -0.0 9.999999; echo
done
for f in %.3f %10.2f %-10.2f %+f '% f' %010.2f '%#g' '%#.0f' '%#.0e' %.0f %.0g %.2e %-+12.3g; do
    printf "$f [$f]\n" 2.5 3.5
done
printf '%f|%e|%g|\n' inf -inf nan; printf '%05.1f|%-6e|\n' inf nan; printf '%F %E %G\n' nan inf -inf
printf '%*.*f|\n' 10 2 3.14159; printf '%*.*f|\n' -10 -2 3.14159; printf '%.*f|\n' -1 3.14159
printf '%f %f %f %f %f %f %f\n' 0x1A 010 "'a" '"b' +.5 1. ' 1.5'
printf '[%f]\n'; printf '[%.2f]' 1 2 3; echo
printf '%.20f\n' 0.5; printf '%g %.18g\n' 9223372036854775807 0.25
printf -v v '%.3f' 2; echo "$v"
for a in abc 1.5abc '' ' ' '1.5 ' . 1e 1e+ --1 1,5; do printf '%.2f\n' "$a"; echo $?; done
printf '%.1f %.1f\n' x 2.25; echo $?
for a in 1e9999 -1e9999 1e-9999 1e-320 0e-9999 1e9999x; do
    printf '%.3g\n' "$a" 2>/dev/null; echo $?
    m=$(printf '%.0f' "$a" 2>&1 >/dev/null); echo "${m#*printf: }"
done
