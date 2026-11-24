# In posix mode `**` is `*`, and `(.)` is a part of the pattern, not a qualifier (0034).
mkdir -p a/b; touch a/one.md a/b/two.md 'x(.)' y
set -o posix
echo **/*.md
echo a/**
echo *(.)
set +o posix
echo **/*.md
echo *(.)
