// Socket-activated, one-way GPM relay. The client cannot request a VT or
// send commands to the daemon. Only logind's active greeter can subscribe.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <poll.h>
#include <unistd.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <systemd/sd-login.h>
#include <gpm.h>

#include <fcntl.h>
#include <limits.h>
#include <linux/input.h>
#include <sys/ioctl.h>
#include <systemd/sd-device.h>
#include <time.h>

// GPM merges devices. Consult only the built-in pad's current coordinates,
// without grabbing the device or passing raw input to the greeter.
struct pad {
    int fd, x, y;
    long long last_ms;
    int carry[2];
};

static int coordinates(int fd, int *x, int *y) {
    struct input_absinfo a, b;
    if (ioctl(fd, EVIOCGABS(ABS_X), &a) || ioctl(fd, EVIOCGABS(ABS_Y), &b))
        return 0;
    *x = a.value;
    *y = b.value;
    return 1;
}

static struct pad open_pad(void) {
    struct pad pad = {.fd = -1};
    sd_device_enumerator *devices = NULL;
    if (sd_device_enumerator_new(&devices) < 0)
        return pad;
    if (sd_device_enumerator_add_match_subsystem(devices, "input", 1) >= 0) {
        for (sd_device *dev = sd_device_enumerator_get_device_first(devices);
             dev; dev = sd_device_enumerator_get_device_next(devices)) {
            const char *path, *value;
            if (sd_device_get_devname(dev, &path) < 0 ||
                strncmp(path, "/dev/input/event", 16) ||
                sd_device_get_property_value(dev, "ID_INPUT_TOUCHPAD", &value) < 0 ||
                strcmp(value, "1") ||
                sd_device_get_property_value(dev, "ID_INPUT_TOUCHPAD_INTEGRATION", &value) < 0 ||
                strcmp(value, "internal"))
                continue;
            int fd = sd_device_open(dev, O_RDONLY | O_NONBLOCK | O_CLOEXEC);
            if (fd < 0)
                continue;
            if (coordinates(fd, &pad.x, &pad.y)) {
                pad.fd = fd;
                break;
            }
            close(fd);
        }
    }
    sd_device_enumerator_unref(devices);
    return pad;
}

static short scaled(short delta, int gain, int *carry) {
    int total = delta * gain + *carry;
    *carry = total % 100;
    int cells = total / 100;
    return cells > SHRT_MAX ? SHRT_MAX : cells < SHRT_MIN ? SHRT_MIN : cells;
}

static void accelerate(struct pad *pad, Gpm_Event *ev, int x, int y, long long ms) {
    if (x == pad->x && y == pad->y)
        return;
    pad->x = x;
    pad->y = y;
    long long elapsed = ms - pad->last_ms;
    pad->last_ms = ms;
    if (elapsed >= 50) {
        pad->carry[0] = pad->carry[1] = 0;
        return;
    }
    // A series of single-cell reports can still represent a fast swipe.
    int gain = elapsed <= 12 ? 175 : 100 + (int)(50 - elapsed) * 2;
    ev->dx = scaled(ev->dx, gain, &pad->carry[0]);
    ev->dy = scaled(ev->dy, gain, &pad->carry[1]);
}

static void pad_motion(struct pad *pad, Gpm_Event *ev) {
    int x, y;
    struct timespec now;
    if (pad->fd < 0 || !(ev->type & (GPM_MOVE | GPM_DRAG)) ||
        (!ev->dx && !ev->dy) || !coordinates(pad->fd, &x, &y) ||
        clock_gettime(CLOCK_MONOTONIC, &now))
        return;
    accelerate(pad, ev, x, y, now.tv_sec * 1000LL + now.tv_nsec / 1000000);
}

static int allowed(const char *session, unsigned vt) {
    char *class = NULL;
    unsigned current;
    if (sd_session_is_active(session) <= 0 ||
        sd_session_get_vt(session, &current) < 0 || current != vt ||
        sd_session_get_class(session, &class) < 0)
        return 0;
    int ok = strcmp(class, "greeter") == 0;
    free(class);
    return ok;
}

int main(int argc, char **argv) {
    if (argc == 2 && !strcmp(argv[1], "--check-touchpad")) {
        struct pad probe = open_pad();
        puts(probe.fd >= 0 ? "Internal touchpad available" : "No usable internal touchpad");
        return probe.fd < 0;
    }
    const int peer = STDIN_FILENO;
    char *session = NULL;
    unsigned vt;
    sd_login_monitor *monitor = NULL;
    if (sd_login_monitor_new("session", &monitor) < 0 ||
        sd_peer_get_session(peer, &session) < 0 ||
        sd_session_get_vt(session, &vt) < 0 || vt == 0 || vt > 63 ||
        !allowed(session, vt)) {
        fputs("Expected an active greeter session on a VT\n", stderr);
        return 1;
    }

    int fd = socket(AF_UNIX, SOCK_STREAM, 0);
    struct sockaddr_un addr = {.sun_family = AF_UNIX, .sun_path = GPM_NODE_CTL};
    if (fd < 0 || connect(fd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
        perror("GPM connection");
        return 1;
    }
    Gpm_Connect sub = {
        .eventMask = GPM_MOVE | GPM_DRAG | GPM_DOWN | GPM_UP,
        .maxMod = 0xffff, .pid = getpid(), .vc = (int)vt
    };
    if (write(fd, &sub, sizeof(sub)) != sizeof(sub))
        return 1;

    struct pad pad = open_pad();
    Gpm_Event event;
    size_t used = 0;
    struct pollfd fds[] = {
        {peer, POLLIN, 0}, {fd, POLLIN, 0},
        {sd_login_monitor_get_fd(monitor), POLLIN, 0}
    };
    while (poll(fds, 3, -1) > 0) {
        if (fds[0].revents || (fds[1].revents & ~POLLIN))
            break;
        if (fds[2].revents &&
            (sd_login_monitor_flush(monitor) < 0 || !allowed(session, vt)))
            break;
        if (fds[1].revents & POLLIN) {
            unsigned char *buf = (unsigned char *)&event;
            if (used >= sizeof(event))
                break;
            ssize_t n = read(fd, buf + used, sizeof(event) - used);
            if (n <= 0)
                break;
            used += (size_t)n;
            if (used < sizeof(event))
                continue;
            unsigned int magic;
            memcpy(&magic, buf, sizeof(magic));
            if (magic == GPM_MAGIC) {
                used -= sizeof(magic);
                memmove(buf, buf + sizeof(magic), used);
                continue;
            }
            used = 0;
            pad_motion(&pad, &event);
            if (send(peer, buf, sizeof(event), MSG_DONTWAIT | MSG_NOSIGNAL) != sizeof(event))
                break;
        }
    }
    return 0;
}
