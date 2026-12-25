# Contributing

pumice is public to read, use and fork, but it does not take pull requests: a pull request from outside is
closed without review. Bug reports and feature ideas are welcome as [issues](https://github.com/0mega24/pumice/issues).

A good bug report has:

- `psh --version` and the OS;
- the smallest script or key sequence that shows the bug;
- what you saw and what you expected (for POSIX behavior, what `dash` or `bash --posix` do).

Report a security problem privately, not as an issue: see [SECURITY.md](SECURITY.md).

To build and test your own fork, see [AGENTS.md](AGENTS.md) (`nix develop`, then `make check`).
