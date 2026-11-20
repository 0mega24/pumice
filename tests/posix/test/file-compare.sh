# XCU test: -nt, -ot and -ef, with files of known times, a link and a missing file.
: >old
: >new
: >same-age
touch -t 200001010000 old
touch -t 200101010000 new
touch -t 200101010000 same-age
ln new hard
ln -s new soft
test new -nt old; echo "nt-true=$?"
test old -nt new; echo "nt-false=$?"
test new -nt same-age; echo "nt-equal=$?"
test new -nt missing; echo "nt-right-missing=$?"
test missing -nt new; echo "nt-left-missing=$?"
test missing -nt missing2; echo "nt-both-missing=$?"
test old -ot new; echo "ot-true=$?"
test new -ot old; echo "ot-false=$?"
test new -ot same-age; echo "ot-equal=$?"
test missing -ot new; echo "ot-left-missing=$?"
test new -ot missing; echo "ot-right-missing=$?"
test missing -ot missing2; echo "ot-both-missing=$?"
test new -ef hard; echo "ef-hard=$?"
test new -ef soft; echo "ef-soft=$?"
test new -ef new; echo "ef-self=$?"
test new -ef old; echo "ef-other=$?"
test new -ef missing; echo "ef-missing=$?"
test missing -ef missing; echo "ef-both-missing=$?"
test . -ef ./.; echo "ef-dot=$?"
