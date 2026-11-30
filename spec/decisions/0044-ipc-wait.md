# 0044: Where the shell answers on its IPC socket

Status: accepted, 2026-11-30. Adds details to 0014.

## Context

0014 gives the socket and the protocol, not the place in the shell that reads it. A thread breaks `fork`: the child gets the
locks of the other thread and no owner of them.

## Decision: the wait for a key

No thread. The listening socket and each connection are descriptors that the wait for a key also polls, as the pipes of the async
prompt segments are. Accept, read and write never block.

- The shell answers while the editor waits for a key, also at `PS2`. While a command runs, also a function of a key or a
  completion, it does not answer: a client waits until the next prompt. A client sets its own time limit.
- A shell with no editor (`-i` with a command, a script or input that is not a terminal) has no such wait, so it has no socket.
- The socket opens after the startup files, so `psh.opt.ipc = false` in `config.lua` or `.pshrc` turns it off. The same set
  later closes it. `true` after the start does not open it.
- A relative `XDG_RUNTIME_DIR` counts as none (XDG Base Directory).
- With a socket, the shell catches `SIGHUP` when no trap has it and it is not ignored: it removes the socket and ends by that
  signal, as before. A subshell and a program get the action of the start.
- `SIGKILL` leaves the file. The next shell removes it. A `<pid>.new` file stays while a process with that ID runs,
  because its socket may not listen yet.

## Decision: the files

- The shell removes or replaces only a socket. Another file with the name of the socket stays, and the shell has no socket.
  At its end it removes the file only when that is still the socket that it made (device and inode).
- The bind runs with the umask 0177, so the socket never has a wider mode than 0600.
- `XDG_RUNTIME_DIR` must belong to the user and must not be writable by group or others. A symbolic link is refused too.
  Then no other user can change the name of `pumice` or of a file in it between the checks and their use. This is a few
  lines of the standard library. The other way, work through a descriptor of the checked folder, has no bind relative to
  a descriptor: it needs paths through `/proc/self/fd` and more calls in `sys.rs`.
- Not checked: the folders above `XDG_RUNTIME_DIR`. Processes of the same user, and root, can change each of these files.

## Decision: the crate feature

`nix` gets its feature `socket`: `getsockopt` with `SO_PEERCRED`, and a connect that does not block, which finds a stale socket.
Rust has `peer_cred` of a Unix stream only as an unstable function. The feature adds one crate that `nix` needs for
it, `memoffset` (MIT); its build script uses `autocfg`, which was there.

## Decision: replies

- Success: `{"id": n, "ok": <result>}`. `query` gives the object `{"pid", "tty", "cwd", "job", "status"}`.
- Failure: `{"id": n, "ok": false, "error": "..."}`. `id` is the one of the request, or `null`.
- `job` is the text of the current job when it runs, else of the newest running one, else `null`.
- An unknown or missing `op`: the error `unknown operation`. The connection stays, so a newer client can try another one.
- A request has at most 65,536 bytes before its newline. A longer one, or a line that is not JSON, gets an error reply and
  the connection closes.

## Decision: the operations that change a shell

- The `args` of a request: `reload` has `{"what": "lua"|"rc"|"all"}`, `set` has `{"scope": "var"|"env", "name",
  "value"}`, and `event` has `{"name", "data"}`, where `data` is a string, `null` or not there.
- The operations wait in a queue and run in the order in which the shell read them, before it draws a `PS1`
  prompt: after a command, and at once when it waits for a key at `PS1`, where it then draws the prompt again. At
  `PS2` they wait for the next `PS1`. They do not change `$?`.
- The reply `{"id": n, "ok": true}` goes out after the operation ran, a failure with its `error`. Wrong `args`
  get their error then too.
- At most 16 operations wait: one more gets the failure `busy` and does not run. The queue holds no connection
  open. The operation of a connection that closed also runs, and its reply goes nowhere. A client that closed only
  its sending side gets the reply when the shell has not read that end yet.
- `reload lua` makes a new Lua state and runs `config.lua`, its plugins and its integrations in it, so no hook
  runs twice. What `.pshrc` made with `lua` is gone until `.pshrc` runs again. `rc` runs `.pshrc`. `all` does
  both in the order of the start. `~/.profile`, the file of `ENV` and the `startup` hooks do not run. The reply
  is a failure when `config.lua` has an error or a syntax error stops `.pshrc`.
- `event` calls the hooks of the event `ipc` with the name and the data, so Lua needs no new function. The reply
  is `ok` also when a hook fails: the shell shows the error, as for each hook.

## Decision: the client

- `psh --ctl [--pid N | --all] OP [ARGS...]`, with the operations `query`, `reload lua|rc|all`,
  `set var|env NAME VALUE` and `event NAME [DATA]`. `--ctl` must be the first option. The client reads no
  startup file and starts no shell. Restricted mode refuses it.
- It uses the sockets in `$XDG_RUNTIME_DIR/pumice` that do not refuse a connection: a shell with a full queue of
  connections counts. It checks with `SO_PEERCRED` too, so it sends nothing to a process of another user.
- With no `--pid` and no `--all`, there must be one live socket, else the error lists the process IDs.
- It writes one line for each shell, in the order of the process IDs: the reply with the `pid` added.
- It asks the shells one after another. Each has 5 s from the connect to the end of its reply, so `--all` can take
  5 s for each shell. A thread talks to the shell, so that one limit holds for the connect, the write and the read.
  The client never forks; the shell still has no thread.
- A reply line has at most 65,536 bytes with its newline. A shell with no reply in time, or with a longer one, gets
  a failure line. A request that a shell got stays: that shell can still run it at its next prompt.
- Exit status: 0 when each reply is `ok`, 1 when one is not, 2 for a usage error or no shell.

## Decision: slow and silent clients

- A client that sends nothing, or part of a line, only holds a connection. The shell has at most 128: one more gets the
  failure `busy`, with the `id` `null`, and is closed, so that a client that waits keeps its turn. 128 silent clients
  thus keep new ones out until they go: they are programs of the same user.
- A client that does not read its replies is closed when the buffer of the socket is full. The shell keeps no output for it.
- A client that goes away gives no `SIGPIPE`.
- Each wake reads at most 4,096 bytes of one connection, so a client that sends without end does not stop the keys. It can
  delay other clients: it is a program of the same user, which can also signal the shell.
- A client of another user is closed before the shell reads from it.

## Consequences

- `psh --ctl` gets no reply from a shell that runs a command until that command ends.
