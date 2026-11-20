/* limit SECONDS COMMAND [ARG...]: run COMMAND and kill it after SECONDS.
 *
 * coreutils timeout resets ignored signals and changes the process group, which breaks tests that
 * check inherited signal dispositions and job control. This helper only forks and execs.
 * A job-control shell that is killed cannot give the terminal back, and the next one would loop on
 * SIGTTIN; so this helper takes the terminal back, as an interactive parent shell does.
 * Exit status: that of COMMAND, 128 + n if a signal n ended it, 124 after the time limit. */
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

static volatile sig_atomic_t expired;

static void on_alarm(int sig)
{
    (void)sig;
    expired = 1;
}

static void restore_terminal(pid_t saved)
{
    int tty = saved < 0 ? -1 : open("/dev/tty", O_RDWR | O_CLOEXEC);
    if (tty < 0)
        return;
    if (tcgetpgrp(tty) == saved) {
        close(tty);
        return;
    }
    /* tcsetpgrp from a background group raises SIGTTOU; ignore it for this call only. */
    struct sigaction ign = {.sa_handler = SIG_IGN};
    struct sigaction old;
    sigemptyset(&ign.sa_mask);
    sigaction(SIGTTOU, &ign, &old);
    tcsetpgrp(tty, saved);
    sigaction(SIGTTOU, &old, NULL);
    close(tty);
}

int main(int argc, char **argv)
{
    if (argc < 3)
        return 125;
    int seconds = atoi(argv[1]);
    /* The shell under test may have its stdin redirected; the terminal is the controlling one. */
    int tty = open("/dev/tty", O_RDWR | O_CLOEXEC);
    pid_t saved = tty >= 0 ? tcgetpgrp(tty) : -1;
    if (tty >= 0)
        close(tty);
    pid_t child = fork();
    if (child < 0)
        return 125;
    if (child == 0) {
        /* A launcher can start the harness with signals blocked; the shell under test must get
         * them, or its trap tests depend on the launcher. */
        sigset_t none;
        sigemptyset(&none);
        sigprocmask(SIG_SETMASK, &none, NULL);
        execvp(argv[2], &argv[2]);
        _exit(errno == ENOENT ? 127 : 126);
    }
    struct sigaction sa;
    sa.sa_handler = on_alarm;
    sa.sa_flags = 0;
    sigemptyset(&sa.sa_mask);
    sigaction(SIGALRM, &sa, NULL);
    alarm((unsigned)seconds);
    int status;
    for (;;) {
        pid_t r = waitpid(child, &status, 0);
        if (r == child)
            break;
        if (expired) {
            kill(child, SIGKILL);
            waitpid(child, &status, 0);
            /* No restore here: when the shell is killed at the limit, the kernel's hang-up of
             * the foreground group, when the session ends, reaches the processes it left. */
            return 124;
        }
    }
    if (WIFSIGNALED(status))
        restore_terminal(saved);
    if (WIFEXITED(status))
        return WEXITSTATUS(status);
    return 128 + WTERMSIG(status);
}
