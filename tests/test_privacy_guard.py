"""The app must never reach the internet by itself, so the tests can't either.

pyproject.toml passes --allow-hosts=127.0.0.1,::1 to pytest. If someone removes that
setting, or code under test starts calling out, these tests say so.
"""

import asyncio
import socket

import pytest
from pytest_socket import SocketBlockedError, SocketConnectBlockedError

# An address reserved for documentation: nothing real ever answers there.
OUTSIDE = ("192.0.2.1", 443)


@pytest.mark.filterwarnings("ignore:A test tried to use socket")
def test_the_internet_is_out_of_reach():
    with pytest.raises((SocketBlockedError, SocketConnectBlockedError)):
        socket.create_connection(OUTSIDE, timeout=1)


async def test_this_computer_is_reachable():
    async def answer(reader, writer):
        writer.write(b"ok")
        await writer.drain()
        writer.close()

    server = await asyncio.start_server(answer, "127.0.0.1", 0)
    port = server.sockets[0].getsockname()[1]
    async with server:
        reader, writer = await asyncio.open_connection("127.0.0.1", port)
        assert await reader.read() == b"ok"
        writer.close()
        await writer.wait_closed()
