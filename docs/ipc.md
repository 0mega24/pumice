# Control a running shell

Every interactive `psh` opens a control socket. `psh --ctl` talks to it from another terminal, a cron job or an editor:
reload your config in all open shells, set a variable, ask where a shell is, or fire an event that your Lua hooks
catch.

```console
$ psh --ctl --all reload lua
{"id":1,"ok":true,"pid":1565947}
```

## The rules

- **Only an interactive shell listens**, and only while it waits for a key at the prompt. A script, `--agent`, a
  restricted shell and `psh -c` have no socket.
- **Only your own uid may connect.** The kernel tells the shell who the peer is (`SO_PEERCRED`), and another uid is
  refused. The socket is `$XDG_RUNTIME_DIR/pumice/<pid>.sock`, in a folder with mode 0700, and the socket has mode
  0600.
- The shell answers at the prompt, not in the middle of a command. While a program runs, `psh --ctl` waits for the
  next prompt.
- `psh.opt.ipc = false` in `config.lua` turns the socket off.

```console
$ ls -l $XDG_RUNTIME_DIR/pumice
total 0
srw------- 1 you you 0 Dec  2 15:10 1565947.sock
```

## The commands

![psh --ctl query as a table, then a reload that changes the prompt, then a variable set from outside](demo/features/control.gif)

```text
psh --ctl [--pid N | --all] query
psh --ctl [--pid N | --all] reload lua|rc|all
psh --ctl [--pid N | --all] set var|env NAME VALUE
psh --ctl [--pid N | --all] event NAME [DATA]
```

With no `--pid` and no `--all`, the command goes to your only shell. If you have two or more, `--ctl` names them and
asks for `--pid` or `--all`. Each reply is one line of JSON, with the `pid` of the shell added.

### `query`

Where is this shell, and what does it do?

```console
$ psh --ctl query
{"id":1,"ok":{"cwd":"/home/you","job":null,"pid":1565947,"status":0,"tty":"/dev/pts/3"},"pid":1565947}
```

`job` is the text of the running job, or `null`. `status` is `$?` of the last command. `--all` asks every shell:

```console
$ psh --ctl --all query
{"id":1,"ok":{"cwd":"/home/you","job":null,"pid":1565947,"status":0,"tty":"/dev/pts/3"},"pid":1565947}
```

### `reload`

Reads `config.lua` (`lua`), `~/.pshrc` (`rc`) or both (`all`) again, at the next prompt:

```console
$ psh --ctl reload lua
{"id":1,"ok":true,"pid":1565947}
```

Edit your config, run `psh --ctl --all reload lua`, and every open shell has it.

### `set`

Sets a shell variable (`var`) or an environment variable (`env`) in the running shell:

```console
$ psh --ctl set var GREETING hello
{"id":1,"ok":true,"pid":1565947}
```

A moment later, the shell itself prints it:

```console
$ echo "$GREETING"
hello
```

Use `env` when programs that you start next must see it. The change runs before the next `PS1` prompt and does not
change `$?`.

### `event`

Calls the Lua hooks of the `ipc` event with a name and a text:

```console
$ psh --ctl event deploy done
{"id":1,"ok":true,"pid":1565947}
```

In `config.lua`:

```lua
psh.hook("ipc", function(name, data)
    if name == "deploy" then
        io.stderr:write("deploy ", tostring(data), "\n")
    end
end)
```

This is how a build script, an editor or a window manager tells a shell something without a signal or a file.

## Errors

A pid that has no shell is an error of `--ctl` with status 2:

```console
$ psh --ctl --pid 1 query
psh: --ctl: no shell
```

A request has at most 65,536 bytes. An unknown `op` gets `unknown operation` and the connection stays open. Stale
sockets of dead shells are removed when the next shell starts, but only sockets of your own uid that refuse a
connection.

## Writing your own client

The protocol is JSON lines on a Unix socket: send `{"id": 1, "op": "query", "args": {}}` and a newline, and read one
line. The `op` values are the four above, and `args` follow `psh --ctl`: `{"what": "lua"}` for `reload`,
`{"scope": "var", "name": "A", "value": "b"}` for `set`, and `{"name": "deploy", "data": "done"}` for `event`. The
shell checks the uid of every connection, so a client must run as you.
