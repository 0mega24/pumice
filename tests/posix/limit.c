/* limit SECONDS COMMAND [ARG...]: run COMMAND and kill it after SECONDS.
 *
 * coreutils timeout resets ignored signals and changes the process group, which breaks tests that
 * check inherited signal dispositions and job control. This helper only forks and execs.
 * Exit status: that of COMMAND, 128 + n if a signal n ended it, 124 after the time limit. */
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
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

int main(int argc, char **argv)
{
    if (argc < 3)
        return 125;
    int seconds = atoi(argv[1]);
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
            return 124;
        }
    }
    if (WIFEXITED(status))
        return WEXITSTATUS(status);
    return 128 + WTERMSIG(status);
}
