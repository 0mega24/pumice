XDG_CONFIG_HOME=$PWD/c XDG_DATA_HOME=$PWD/d
lock=c/pumice/plugins.lock
plugin 2>&1; echo $?
plugin nope 2>&1; echo $?
plugin add 2>&1; echo $?
plugin add a b c 2>&1; echo $?
plugin list; echo $?
plugin remove demo 2>&1; echo $?
plugin remove ../x 2>&1; echo $?
plugin update demo 2>&1; echo $?
mkdir -p c/pumice d/pumice/plugins/demo
commit=0123456789012345678901234567890123456789
cat >$lock <<END
{ "version": 1, "plugins": { "demo": { "url": "https://x.invalid/demo", "commit": "$commit" },
  "a": { "url": "https://x.invalid/a", "commit": "$commit" } } }
END
plugin list; echo $?
plugin remove a demo; echo $?
ls d/pumice/plugins; cat $lock
for text in '{' '[]' '{ "version": 2, "plugins": {} }' '{ "version": 1 }' \
    '{ "version": 1, "plugins": { "../x": { "url": "u", "commit": "c" } } }' \
    '{ "version": 1, "plugins": { "x": { "url": "u" } } }'; do
    echo "$text" >$lock
    plugin remove demo 2>/dev/null; echo $?
    [ "$(cat $lock)" = "$text" ] && echo kept
done
