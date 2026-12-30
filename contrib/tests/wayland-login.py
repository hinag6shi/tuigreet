"""Run a release binary in a private headless Cage with a test greetd socket."""
import json
import os
import socket
import struct
import subprocess
import sys
import tempfile
import time


def receive(conn, kind):
    size, = struct.unpack("=I", conn.recv(4, socket.MSG_WAITALL))
    assert 0 < size < 65536
    request = json.loads(conn.recv(size, socket.MSG_WAITALL))
    assert request["type"] == kind, (kind, request["type"])
    return request


def send(conn, kind, **fields):
    data = json.dumps(dict(type=kind, **fields)).encode()
    conn.sendall(struct.pack("=I", len(data)) + data)


def enter(value):
    time.sleep(0.35)
    subprocess.run(["wtype", "-s", "250", "-d", "30", value, "-k", "Return"], check=True, timeout=3)


def exercise(server):
    conn, _ = server.accept()
    conn.settimeout(5)
    time.sleep(0.9)
    enter("demo")
    for attempt in range(2):
        assert receive(conn, "create_session")["username"] == "demo"
        send(conn, "auth_message", auth_message_type="secret", auth_message="Password: ")
        enter("sample")
        assert receive(conn, "post_auth_message_response")["response"] == "sample"
        if not attempt:
            send(conn, "error", error_type="auth_error", description="retry")
            receive(conn, "cancel_session")
            conn.close()
            conn, _ = server.accept()
            conn.settimeout(5)
    send(conn, "auth_message", auth_message_type="secret", auth_message="PIN: ")
    enter("1234")
    assert receive(conn, "post_auth_message_response")["response"] == "1234"
    send(conn, "success")
    assert receive(conn, "start_session")["cmd"] == ["/bin/true"]
    send(conn, "success")
    conn.close()


def main():
    with tempfile.TemporaryDirectory() as runtime, socket.socket(socket.AF_UNIX) as server:
        env = dict(os.environ, XDG_RUNTIME_DIR=runtime, GREETD_SOCK=runtime + "/test.sock",
                   WLR_BACKENDS="headless", WLR_RENDERER="pixman", WLR_LIBINPUT_NO_DEVICES="1")
        for key in ("WAYLAND_DISPLAY", "DISPLAY", "WAYLAND_SOCKET"):
            env.pop(key, None)
        server.bind(env["GREETD_SOCK"])
        server.listen()
        server.settimeout(6)
        # Only the child of this isolated Cage receives the virtual keyboard.
        with subprocess.Popen(["cage", "--", sys.executable, __file__, "child",
                               str(server.fileno()), sys.argv[1]], env=env,
                              pass_fds=(server.fileno(),)) as cage:
            assert cage.wait(timeout=20) == 0
            assert os.path.exists(runtime + "/passed")


if __name__ == "__main__":
    if len(sys.argv) == 2:
        main()
    else:
        with socket.socket(fileno=int(sys.argv[2])) as server:
            server.settimeout(6)
            app = subprocess.Popen([sys.argv[3], "--graphics", "--no-config", "--cmd", "/bin/true"])
            try:
                exercise(server)
                assert app.wait(timeout=4) == 0
                open(os.environ["XDG_RUNTIME_DIR"] + "/passed", "w").close()
            finally:
                app.kill()
                app.wait()
