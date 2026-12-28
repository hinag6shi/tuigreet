"""Run after cargo build --release to check burst input in a Linux PTY."""

import os
import pty
import select
import subprocess
import tempfile
import termios
import time
from pathlib import Path


def read_output(fd, seconds):
    output = bytearray()
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if not select.select([fd], [], [], max(0, end - time.monotonic()))[0]:
            break
        output.extend(os.read(fd, 65536))
        if output.endswith(b"\x1b[6n"):
            os.write(fd, b"\x1b[1;1R")
    return output


def check(master, slave, config):
    termios.tcsetwinsize(slave, (40, 120))
    with subprocess.Popen(
        ["target/release/tuigreet", "--mock", "--config", str(config)],
        stdin=slave, stdout=slave, stderr=slave,
        env=dict(os.environ, TERM="xterm-256color", LANG="en_US.UTF-8", LANGUAGE="en_US"),
    ) as proc:
        try:
            assert b"?1003h" in read_output(master, 1), "mouse reporting disabled"
            # Each burst exceeds the terminal reader's 1024-byte buffer.
            burst = b"".join(f"\x1b[<35;{x};4M".encode() for x in range(1, 101))
            for _ in range(50):
                assert os.write(master, burst) == len(burst)
                time.sleep(0.005)
            output = read_output(master, 0.6)
            draws = output.count("○".encode())
            print(f"5000 motions, {draws} pointer draws")
            assert 0 < draws < 40
            assert b"4;100H" in output, "final position missing"
            os.write(master, b"a")
            assert b"4;100H" in read_output(master, 0.5), "key did not clear cursor"
        finally:
            proc.terminate()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory:
        config = Path(directory) / "preview.toml"
        config.write_text('[terminal]\nmouse_cursor = "circle"\n')
        master, slave = pty.openpty()
        try:
            check(master, slave, config)
        finally:
            os.close(master)
            os.close(slave)
