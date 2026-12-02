# In posix mode `**` is `*`, and `(.)` is a part of the pattern, not a qualifier.
mkdir -p a/b; touch a/one.md a/b/two.md 'x(.)' y
set -o posix
echo **/*.md
echo a/**
echo *(.)
set +o posix
echo **/*.md
echo *(.)
