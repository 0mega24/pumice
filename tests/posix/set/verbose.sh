# set -v writes each line that the shell reads to standard error, before it runs the command.
exec 2>&1
echo before
set -v
echo a; echo b # trailing comment
# a comment

if true; then
  echo c
fi
eval 'echo from-eval'
x=$(echo sub
)
set +v
echo after
