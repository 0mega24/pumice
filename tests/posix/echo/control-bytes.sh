# dash echo: \a \b \f \r \v and a NUL from \0.
echo 'x\ay\bz\fw\rq\vr' | od -An -c
echo 'nul\0' | od -An -c
