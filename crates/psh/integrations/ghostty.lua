-- The parts of Ghostty's own shell integration that psh does not write itself (marks, folder and title
-- it has): bar cursor, `sudo` and `ssh` that keep the terminal setup, and Ghostty's folder on `PATH`.
-- Only in Ghostty. Not done: the terminfo install of `ssh-terminfo`, and a block cursor in vi mode.
local env = psh.env
if not (env.TERM_PROGRAM == "ghostty" or env.GHOSTTY_RESOURCES_DIR or env.TERM == "xterm-ghostty") then
    return
end

-- cursor: a bar at the prompt, the default of the terminal while a command runs.
psh.hook("prompt", function()
    io.stdout:write("\27[5 q")
end)
psh.hook("pre_exec", function()
    io.stdout:write("\27[0 q")
end)

-- path: this is what makes `ghostty +ssh-cache` found.
local bin = env.GHOSTTY_BIN_DIR
if bin and bin ~= "" and not (":" .. (env.PATH or "") .. ":"):find(":" .. bin .. ":", 1, true) then
    env.PATH = (env.PATH or "") .. ":" .. bin
end

-- Functions, not Lua commands: sudo and ssh keep the terminal, the signals and the status.
-- sudo: keeps TERMINFO, but not for sudoedit.
-- ssh: the host gets TERM=xterm-ghostty only when `ghostty +ssh-cache` says it has the terminfo.
psh.run([==[
sudo() {
    local _a
    if [ -n "${TERMINFO-}" ]; then
        for _a in "$@"; do
            case $_a in -e|--edit) command sudo "$@"; return;; esac
        done
        command sudo --preserve-env=TERMINFO "$@"
    else
        command sudo "$@"
    fi
}
ssh() {
    local _t=xterm-256color _h
    if [ -x "${GHOSTTY_BIN_DIR-}/ghostty" ]; then
        _h=$(command ssh -G "$@" 2>/dev/null | while read -r _k _v; do
            case $_k in user) _u=$_v;; hostname) echo "$_u@$_v"; break;; esac
        done)
        [ -n "$_h" ] && "$GHOSTTY_BIN_DIR/ghostty" +ssh-cache --host="$_h" >/dev/null 2>&1 && _t=xterm-ghostty
    fi
    TERM=$_t command ssh -o "SetEnv COLORTERM=truecolor" -o "SendEnv TERM_PROGRAM TERM_PROGRAM_VERSION" "$@"
}
]==])
