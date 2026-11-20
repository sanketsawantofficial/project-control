"""Small network helpers: which of this computer's addresses a phone can reach."""

import ipaddress
import socket


def is_home_address(address: str) -> bool:
    """True for the private addresses home routers hand out, such as 192.168.1.23."""
    try:
        ip = ipaddress.ip_address(address)
    except ValueError:
        return False
    return ip.version == 4 and ip.is_private and not ip.is_loopback and not ip.is_link_local


def is_this_computer(address: str | None) -> bool:
    """True when a request came from this computer itself, not from the network."""
    if not address:
        return False
    try:
        return ipaddress.ip_address(address.split("%")[0]).is_loopback
    except ValueError:
        return False


def lan_addresses() -> list[str]:
    """This computer's addresses on the home network, the most likely one first."""
    found: list[str] = []
    try:
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
            # Nothing is sent. Connecting a UDP socket only asks the system which of
            # our addresses it would use. 192.0.2.1 is reserved for documentation.
            probe.connect(("192.0.2.1", 9))
            found.append(probe.getsockname()[0])
    except OSError:
        pass
    try:
        found += socket.gethostbyname_ex(socket.gethostname())[2]
    except OSError:
        pass
    return [address for address in dict.fromkeys(found) if is_home_address(address)]
