# `eval --` (bash) skips the first `--`.
eval -- 'echo one'; echo $?
eval -- 'compat_files=()'; echo "$? ${#compat_files[@]}"
eval --; echo $?
eval -- echo -- two
