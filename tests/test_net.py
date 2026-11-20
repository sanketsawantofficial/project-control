"""Which addresses count as the home network."""

import socket

from project_control.system import net


def test_home_addresses():
    assert net.is_home_address("192.168.1.23")
    assert net.is_home_address("10.0.0.7")
    assert net.is_home_address("172.20.4.4")
    assert not net.is_home_address("127.0.0.1")  # this computer only
    assert not net.is_home_address("169.254.10.10")  # no router gave this one out
    assert not net.is_home_address("8.8.8.8")  # the internet
    assert not net.is_home_address("fe80::1")
    assert not net.is_home_address("not an address")


def test_this_computer():
    assert net.is_this_computer("127.0.0.1")
    assert net.is_this_computer("::1")
    assert not net.is_this_computer("192.168.1.23")
    assert not net.is_this_computer(None)
    assert not net.is_this_computer("garbage")


def test_lan_addresses_keeps_only_home_addresses_best_first(monkeypatch):
    class Probe:
        def __init__(self, *_):
            pass

        def __enter__(self):
            return self

        def __exit__(self, *_):
            return False

        def connect(self, _address):
            pass

        def getsockname(self):
            return ("192.168.1.23", 50000)

    monkeypatch.setattr(socket, "socket", Probe)
    monkeypatch.setattr(socket, "gethostname", lambda: "laptop")
    monkeypatch.setattr(
        socket,
        "gethostbyname_ex",
        lambda _name: ("laptop", [], ["127.0.0.1", "192.168.56.1", "192.168.1.23", "8.8.4.4"]),
    )
    assert net.lan_addresses() == ["192.168.1.23", "192.168.56.1"]


def test_lan_addresses_survives_a_computer_with_no_network(monkeypatch):
    def no_network(*_):
        raise OSError("Network is unreachable")

    monkeypatch.setattr(socket, "socket", no_network)
    monkeypatch.setattr(socket, "gethostbyname_ex", no_network)
    assert net.lan_addresses() == []
