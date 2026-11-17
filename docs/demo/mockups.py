"""Renders the v1 mockup images in docs/demo/ with vhs, the same renderer as works-today.gif.

These show planned v1 output, not what psh prints today. Colors are the author's Ghostty palette.
Run from the repo root: nix shell nixpkgs#vhs -c python3 docs/demo/mockups.py
"""

import os
import subprocess
import tempfile


def rgb(hex_color, bold=False):
    r, g, b = (int(hex_color[i : i + 2], 16) for i in (1, 3, 5))
    return f"\x1b[{'1;' if bold else ''}38;2;{r};{g};{b}m"


R = "\x1b[0m"
FG = rgb("#e4dfe9")
DIM = rgb("#5589b1")
BLUE = rgb("#72bbdf")
BLUEB = rgb("#72bbdf", bold=True)
CYAN = rgb("#92d2ea")
AMBER = rgb("#ebb580")
AMBERB = rgb("#ebb580", bold=True)
SAND = rgb("#c39b77")
TEAL = rgb("#87b3bc")
OLIVE = rgb("#b3ab92")
GHOST = rgb("#5f5a7a")


def prompt(cwd="demo"):
    return f"{BLUEB}{cwd} {AMBERB}${R} "


def table(headers, rows):
    """Box table in the planned |> output style: dim borders, amber headers, dim index."""
    cols = ["#"] + headers
    data = [[str(i)] + r for i, r in enumerate(rows)]
    widths = [max(len(c), *(len(r[j]) for r in data)) for j, c in enumerate(cols)]

    def line(left, mid, right):
        return DIM + left + mid.join("─" * (w + 2) for w in widths) + right + R

    def cells(values, header):
        out = []
        for j, v in enumerate(values):
            num = v.replace(".", "").isdigit()
            text = v.rjust(widths[j]) if num or j == 0 else v.ljust(widths[j])
            color = AMBERB if header else (DIM if j == 0 else (BLUE if num else FG))
            out.append(f" {color}{text}{R} ")
        sep = f"{DIM}│{R}"
        return sep + sep.join(out) + sep

    lines = [line("╭", "┬", "╮"), cells(cols, True), line("├", "┼", "┤")]
    lines += [cells(r, False) for r in data]
    lines.append(line("╰", "┴", "╯"))
    return "\n".join(lines)


MOCKUPS = {
    "interactive": "\n".join(
        [
            f"{prompt('~/projects/pumice')}{CYAN}git{R} {FG}sw{R}{GHOST}itch feat/lexer{R}",
            "",
            f"  {AMBER}switch{R}     {DIM}Switch branches{R}",
            f"  {FG}show{R}       {DIM}Show various types of objects{R}",
            f"  {FG}shortlog{R}   {DIM}Summarize git log output{R}",
            f"  {FG}stash{R}      {DIM}Stash the changes in a dirty working directory{R}",
        ]
    ),
    "habits": "\n".join(
        [
            f'{prompt()}{CYAN}for{R} f {CYAN}in{R} *.log; {CYAN}do{R} gzip {OLIVE}"$f"{R}; {CYAN}done{R}'
            f"             {DIM}# POSIX{R}",
            f"{prompt()}branch={OLIVE}feat/lexer{R}",
            f"{prompt()}{CYAN}[[{R} {TEAL}$branch{R} {AMBER}=~{R} {OLIVE}^feat/{R} {CYAN}]]{R} "
            f'{AMBER}&&{R} {CYAN}echo{R} {OLIVE}"feature branch"{R}  {DIM}# bash{R}',
            "feature branch",
            f"{prompt()}{CYAN}print{R} {TEAL}-l{R} {OLIVE}**/*.rs(.om[1,3]){R}"
            f"                     {DIM}# zsh{R}",
            "crates/psh/src/exec.rs",
            "crates/psh/src/sys.rs",
            "crates/psh-syntax/src/word.rs",
        ]
    ),
    "tables": "\n".join(
        [
            f"{prompt()}{CYAN}ps{R} aux {AMBERB}|>{R} {CYAN}from{R} ssv {AMBERB}|>{R} {CYAN}where{R} cpu "
            f"{AMBER}>{R} {BLUE}10{R} {AMBERB}|>{R} {CYAN}select{R} pid command cpu",
            table(["pid", "command", "cpu"], [["4121", "cargo", "12.4"], ["3310", "firefox", "31.0"]]),
        ]
    ),
    "sql": "\n".join(
        [
            f"{prompt()}{CYAN}open{R} sales.csv {AMBERB}|>{R} {CYAN}sql{R} "
            f'{OLIVE}"select region, sum(total) as total{R}',
            f'{DIM}>{R} {OLIVE}from it group by 1"{R}',
            table(["region", "total"], [["EU", "48210.5"], ["US", "39004.0"]]),
        ]
    ),
    "agent": "\n".join(
        [
            f"{prompt()}{CYAN}psh{R} {TEAL}--agent --json-errors --timeout{R} {BLUE}60{R} {TEAL}-c{R} "
            f"{OLIVE}'cat missing.txt'{R}",
            f"{DIM}{{{R}",
            f'  {AMBER}"type"{R}: {OLIVE}"error"{R}, {AMBER}"kind"{R}: {OLIVE}"status"{R}, '
            f'{AMBER}"line"{R}: {BLUE}1{R}, {AMBER}"col"{R}: {BLUE}1{R},',
            f'  {AMBER}"command"{R}: {OLIVE}"cat missing.txt"{R}, {AMBER}"status"{R}: {BLUE}1{R},',
            f'  {AMBER}"message"{R}: {OLIVE}"cat: missing.txt: No such file or directory"{R}',
            f"{DIM}}}{R}",
        ]
    ),
    "restricted": "\n".join(
        [
            f"{DIM}# /etc/pumice/restricted.d/backup.toml, owned by root{R}",
            f"{AMBERB}[profile.backup]{R}",
            f'{TEAL}match{R}    = {{ user = [{OLIVE}"backup"{R}], ssh = {BLUE}true{R} }}',
            f'{TEAL}commands{R} = [{{ path = {OLIVE}"/usr/bin/rsync"{R}, '
            f'args = [{OLIVE}"--server"{R}, {OLIVE}"*"{R}] }}]',
            f'{TEAL}paths{R}    = {{ read = [{OLIVE}"/srv/data"{R}], write = [] }}',
            f'{TEAL}layers{R}   = {{ landlock = {OLIVE}"required"{R}, seccomp = {OLIVE}"default"{R}, '
            f"net = {BLUE}false{R} }}",
        ]
    ),
}


def main():
    out_dir = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(out_dir, "works-today.tape")) as f:
        theme = next(line for line in f if line.startswith("Set Theme"))
    with tempfile.TemporaryDirectory() as tmp:
        for name, text in MOCKUPS.items():
            ans = os.path.join(tmp, f"{name}.ans")
            with open(ans, "w") as f:
                f.write(text)
            lines = text.count("\n") + 1
            tape = os.path.join(tmp, f"{name}.tape")
            with open(tape, "w") as f:
                f.write(
                    f'Output "{tmp}/{name}.gif"\n'
                    'Set Shell "bash"\nSet FontSize 26\nSet LineHeight 1.0\nSet Width 1120\n'
                    f"Set Height {lines * 38 + 66}\nSet Padding 28\n{theme}"
                    f"Hide\nType `PS1= && printf '\\e[?25l' && clear && cat {ans} && sleep 30`\nEnter\nSleep 1s\nShow\n"
                    f'Sleep 200ms\nScreenshot "{out_dir}/mockup-{name}.png"\nSleep 200ms\n'
                )
            subprocess.run(["vhs", tape], check=True, capture_output=True)


if __name__ == "__main__":
    main()
