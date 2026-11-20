# XCU ulimit: every letter that dash has reads a limit.
for l in t f d s c m l p n v w r; do
    ulimit -$l >/dev/null || echo "bad $l"
done
echo done
ulimit -t unlimited; ulimit -t
ulimit -c 0; ulimit -c
ulimit -s 4096; ulimit -s
ulimit -d 8192; ulimit -d
ulimit -v 4096000; ulimit -v
