// LD_PRELOAD shim: lock all current and future pages of the process into RAM before main().
#include <sys/mman.h>
#include <stdio.h>
__attribute__((constructor)) static void lock_all(void) {
    if (mlockall(MCL_CURRENT | MCL_FUTURE) != 0) perror("mlockall");
}
