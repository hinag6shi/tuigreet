#include <assert.h>
#define main relay_main
#include "tuigreet-gpm.c"
#undef main

int main(void) {
    struct pad pad = {.fd = -1};
    Gpm_Event ev = {.dy = 1};
    accelerate(&pad, &ev, 10, 10, 1000);
    assert(ev.dy == 1);
    int distance = 0;
    for (int i = 1; i <= 8; ++i) {
        ev.dy = 1;
        accelerate(&pad, &ev, 10, 10 + i, 1000 + i * 10);
        distance += ev.dy;
    }
    assert(distance == 14);
    ev.dy = -1;
    accelerate(&pad, &ev, 10, 18, 1090);
    assert(ev.dy == -1 && pad.last_ms == 1080);
    accelerate(&pad, &ev, 10, 17, 1200);
    assert(ev.dy == -1);
    ev.dx = 4;
    accelerate(&pad, &ev, 14, 17, 1210);
    assert(ev.dx == 7);
    puts("Fast swipe, stationary pad and fine movement passed");
}
