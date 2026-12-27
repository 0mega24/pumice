# Scripting

Your `sh` scripts run as they are, and so does the bash and zsh that you type from habit:

```console
$ psh -c 'v=(1.2 2.0); [[ ${v[1]} =~ ^([0-9]+) ]] && echo ${BASH_REMATCH[1]}'
2
```

![psh runs a bash array with a regex test, a zsh glob with qualifiers and
bash-completion](img/habits.gif)

## POSIX first

![Brace expansion and arrays work by default, and --posix turns them off](img/features/posix-mode.gif)

psh runs POSIX `sh` scripts and gives the same result as dash. It passes the POSIX test suites of yash and smoosh.
The extensions on this page never change what a valid POSIX script does.

`psh --posix` (or a shell started under the name `sh`) turns the extensions off, so that a script that depends on
them fails the way it would in dash:

```sh
$ psh --pure --posix -c 'echo {a,b}; echo ok'
{a,b}
ok
$ psh --pure --posix -c 'a=(1 2); echo ${a[0]}'
psh: line 1: arrays and `+=` are off in posix mode
$ psh --pure --posix -c '[[ a == a ]]; echo $?'
psh: line 1: `[[` is off in posix mode
1
```

Use `--pure` with `--posix` when you test, so that `~/.pshrc` does not run: it may use `[[`.

Options of the `sh` utility work as you know them: `-c`, `-e`, `-u`, `-x`, `-f`, `-n`, `-v`, `-C`, `-a`, `-b`, `-m`
and `-o pipefail`. A script that is not valid UTF-8 is rejected.

## Recursion that does not end

A function, `eval` or `.` that calls itself without end is an error, not a crash:

```sh
$ psh --pure -c 'f() { f; }; f; echo no'
psh: line 1: f: recursion too deep
```

The script ends with status 1, after its `EXIT` trap. At the prompt, only the line ends. The depth that works depends on
the stack: `ulimit -s` before the call makes it larger. `FUNCNEST=50` sets a limit of 50 function calls.

## What a script reads at start

A script reads `~/.pshrc` up to its guard, so `PATH` and your environment are there, and never `config.lua`. See
[Getting started](getting-started.md#the-three-files). `psh --pure` reads nothing.

## bash

![bash arrays, an associative array and mapfile in psh](img/features/bash-arrays.gif)

Each row is a feature that works, with one example. All of them are off under `--posix`.

| Feature | Example | Result |
|---|---|---|
| Indexed arrays | `a=(one two three); echo ${#a[@]} ${a[-1]}; a+=(four)` | `3 three` |
| Slices | `echo ${a[@]:1:2}` | `two three` |
| Associative arrays | `declare -A age=([ann]=31); echo ${age[ann]} ${!age[@]}` | `31 ann` |
| `local`, `declare`, `source` | `f() { local x=1; echo $x; }` | `1` |
| `[[ ]]` with `==` globs and `=~` | `[[ abc =~ ^a(b)c$ ]] && echo ${BASH_REMATCH[1]}` | `b` |
| `(( ))` and `for ((;;))` | `(( 3 > 2 )) && echo math` | `math` |
| Brace expansion | `echo {1..5} file{.c,.h}` | `1 2 3 4 5 file.c file.h` |
| Parameter operators | `v=banana; echo ${v//a/o} ${v^^} ${v:1:3}` | `bonono BANANA ana` |
| `@` operators | `v='a b'; echo ${v@Q} ${v@U}` | `'a b' A B` (not `@P`) |
| `builtin` | `echo() { :; }; builtin echo hi` | `hi` |
| Here-strings | `cat <<< "here"` | `here` |
| Process substitution | `diff <(echo a) <(echo b)` | a diff |
| `function name { }` | `function g { echo g; }` | `g` |
| `printf -v` and `%q` | `printf -v s '%05.1f' 3.14159` | `003.1` |
| `case` with `;;&` | `case a in a) echo 1;;& *) echo 2;; esac` | `1` then `2` |
| `FUNCNAME`, `BASH_SOURCE` | `echo ${FUNCNAME[0]}` | the function name |
| `FUNCNEST` | `FUNCNEST=50` | a call at level 51 is an error |
| `extglob` | `shopt -s extglob; echo !(*.rs)` | files that do not end in `.rs` |
| `lastpipe` | `shopt -s lastpipe; echo x \| read y; echo $y` | `x` |
| `mapfile` | `mapfile -t L < <(printf 'a\nb\n')` | `L` has 2 lines |
| `complete`, `compgen`, `compopt` | `complete -W 'x y' foo` | a completion spec |
| `shopt` | `shopt -s nocasematch globstar failglob` | the option is set |
| `trap` with `SIG` | `trap 'echo hi' SIGUSR1; kill -s USR1 $$` | `hi` |
| `[[ -o history ]]` | `[[ -o history ]] \|\| echo script` | `script`; true at the prompt |

```sh
$ psh -c 'a=(one two three); [[ ${a[1]} == t* ]] && echo "${a[@]:1}"
v=banana; echo "${v//a/o}"'
two three
bonono
$ psh -c 'declare -A age=([ann]=31 [bob]=27); echo ${age[ann]} ${!age[@]}'
31 ann bob
```

With these, the tools that people source into their shell work as they are: nvm, asdf, sdkman, the conda hook and
bash-completion load with no change. At the prompt, the hooks of zoxide and direnv run too: see
[Hooks from bash and zsh](interactive.md#hooks-from-bash-and-zsh).

## zsh

![A recursive glob, a glob of folders and the two newest files](img/features/zsh-globs.gif)

| Feature | Example | Result |
|---|---|---|
| `**/` and glob qualifiers | `echo *.rs(.)`; `ls *(.om[1,5])` | regular files; the five newest |
| Parameter flags | `v=hello; echo ${(U)v}; a=(x y); echo ${(j:,:)a}` | `HELLO`; `x,y` |
| `setopt` and `unsetopt` | `setopt nullglob err_exit` | the options are set |
| `print` | `print -l a b` | one word on each line |
| `zle -U` | `zle -U 'git status'` | the text is typed at the next prompt |
| `AUTO_CD` | `setopt autocd`, then type a folder name | you `cd` to it |
| Directory stack | `pushd /usr; dirs -v; popd`, `hash -d proj=/tmp; echo ~proj` | the stack; `/tmp` |
| Float arithmetic | `echo $((3.0/2)) $((2**0.5))` | `1.5 1.4142135623730951` |
| `EPOCHSECONDS`, `EPOCHREALTIME` | `echo $EPOCHSECONDS` | the time |
| `${+name}` | `x=1; echo ${+x} ${+nope}` | `1 0` |
| `always` | `{ false; } always { echo clean; }` | `clean`, status 1 |
| `(I)` and `(Ie)` in a subscript | `a=(x y); echo ${a[(I)y]} ${a[(I)z]}` | `2 0`: the last match, counted from 1 |
| `setopt localoptions localtraps` | in a function | its options and traps end with it |
| `cd -q` | `cd -q /tmp` | a `cd` with no `chpwd` hook |

```sh
$ psh -c 'echo *.rs(.om[1,2])'
a.rs b.rs
```

The qualifiers `(.)` for files, `(/)` for folders, `om` to order by modification time and `[1,5]` to cut a range
work. The parameter flags of the zsh `${(...)}` form that psh knows are `U`, `L`, `j`, `s`, `F`, `f`, `k`, `v`, `@`, `q` and `Q`; any other
flag is an error (`unknown parameter flag`), not a silent no-op.

`zle -U text` types `text` at the next prompt as keys, so an arrow moves and a new line runs the line. A program
that read your keys can give them back this way. It works in an interactive shell only, from a function or a startup
file, and `-U` is the only option of `zle`.

## What does not work

pumice runs the common bash and zsh syntax; it does not run the whole of bash or zsh. These are known gaps:

- **Not found as commands:** `autoload`, `zmodload`, `zstyle`, `bindkey`, `emulate`, `repeat`, `disown`, `coproc`,
  `add-zsh-hook` (add the name to `precmd_functions`).
- **Hooks:** `trap` with `DEBUG`, `ERR` or `RETURN`, and `PS0`.
- **Missing syntax:** `select` loops, nested expansions in a zsh flag form (`${(s:,:)${:-a,b}}`), `=(...)` process
  substitution of zsh, `{fd}>` redirections.
- **Missing options:** `declare -l` and `declare -n` (lower case and name references), `typeset -l`, `wait -n`.
- **Missing variables:** `RANDOM`, `PIPESTATUS`, `BASH_VERSION` and `ZSH_VERSION` are not set.
- **Options psh always has:** `unsetopt` of `APPEND_HISTORY`, `INC_APPEND_HISTORY` or `SHARE_HISTORY` is an error.
- **Setopt names** use the names of psh: `setopt` with no argument lists them. An option that psh does not have, such
  as `extended_glob`, is an error. The same feature is `shopt -s extglob`.
- A script (file, `-c` or standard input) that is not valid UTF-8 is rejected.
- Restricted mode has no PID namespace: before Linux 6.12, or with `landlock = "off"`, a permitted program can send a signal
  to another process of the user.

When something here is wrong for a tool that you use, that is a
[bug report](https://github.com/0mega24/pumice/issues) that helps.
