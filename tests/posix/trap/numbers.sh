# trap: a condition can be a signal number; 0 is EXIT. "--" ends the options.
trap -- 'echo usr1' 10
trap 'echo zero' 0
trap
