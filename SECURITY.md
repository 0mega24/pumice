# Security

Report a vulnerability privately through
[GitHub's private reporting](https://github.com/0mega24/pumice/security/advisories/new), not as a public issue.
Say what it lets an attacker do, and give the steps or a script that shows it.

Only the latest release gets fixes.

In scope, among others: a way out of a restricted profile or its sandbox layers (`--restricted`, `--agent`),
code that runs from data that should stay data (a history file, a completion, the `|>` readers), and a release
asset that does not match its `SHA256SUMS`.
