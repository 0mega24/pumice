# `**/` matches zero or more folders; it skips dot folders and symbolic links.
mkdir -p a/b .h l
touch top.md a/one.md a/b/two.md .h/hid.md
ln -s ../a l/link
echo **/*.md
echo a/**/*.md
echo **/b/*.md
echo a/**
echo **/
