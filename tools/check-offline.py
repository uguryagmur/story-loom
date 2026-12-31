#!/usr/bin/env python3
"""The work of tools/check-offline.sh: nothing in StoryLoom may be able to use a network.

It looks at the source of every crate that ends up in the app on any system, StoryLoom's own
included, and at the functions that the Linux program asks the system for.
"""

import json
import os
import re
import subprocess
import sys
from multiprocessing import Pool

TARGETS = [
    "x86_64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-pc-windows-msvc",
]

# What code needs to talk to a network with the standard library, libc, Windows or macOS.
NETWORK = re.compile(
    rb"\b(?:Tcp(?:Stream|Listener)|UdpSocket|ToSocketAddrs|std::net|AF_INET6?|getaddrinfo"
    rb"|libc::(?:socket|connect)|fn socket|rustix::net|IORING_OP_CONNECT"
    rb"|WinSock|WSA(?:Socket|Startup)\w*|WinHttp\w*|InternetOpen\w*|URLDownload\w*|ws2_32"
    rb"|NSURLSession\w*|NSURLConnection|CFSocket\w*|CFNetwork|nw_connection\w*)\b"
)

BINDINGS = "only names the functions of the system; every crate that calls them is looked at, too"
VALUES = "reads and writes addresses as values and never connects"
# Crates that may contain such words, why, and which of their features have to stay off.
ALLOWED = {
    "core-foundation-sys": (BINDINGS, []),
    "libc": (BINDINGS, []),
    "linux-raw-sys": (BINDINGS, []),
    "objc2-core-foundation": (BINDINGS, ["CFSocket"]),
    "objc2-foundation": (BINDINGS, ["NSURLSession", "NSURLConnection", "NSNetServices"]),
    "windows": (BINDINGS, ["Win32_Networking"]),
    "windows-sys": (BINDINGS, ["Win32_Networking_WinHttp", "Win32_Networking_WinInet"]),
    "nix": (BINDINGS, ["net", "socket"]),
    "rustix": (BINDINGS, ["io_uring"]),
    "log": (VALUES, []),
    "serde": (VALUES, []),
    "serde_core": (VALUES, []),
    "zvariant": (VALUES, []),
    "polling": ("waits for files and local sockets that others have opened", []),
    "calloop": ("a pair of local sockets in its own tests", []),
    "wayland-backend": ("the local socket of the Wayland desktop", []),
    "x11rb": ("the local socket of the X11 desktop; TCP to another computer is refused by the guard", []),
    "zbus": ("D-Bus, the local socket for file dialogs and screen readers; TCP is refused by the guard", ["tokio"]),
    "async-io": ("waits for the socket of D-Bus, for zbus", []),
    "storyloom": ("src/guard.rs names what it forbids", []),
}
# System libraries that crates may link.
LIBRARIES = {"objc_0_3"}

# The functions of the C library around sockets, and those the Linux program may ask for: what
# a client of a local socket needs. getaddrinfo comes with the TCP code of x11rb and zbus.
SOCKETS = set(
    "socket socketpair connect bind listen accept accept4 shutdown send sendto sendmsg sendmmsg"
    " recv recvfrom recvmsg recvmmsg getaddrinfo getnameinfo gethostbyname gethostbyname2"
    " gethostbyname_r gethostbyname2_r gethostbyaddr gethostbyaddr_r res_init res_query res_search"
    " res_nquery res_nsearch if_nametoindex getifaddrs".split()
)
IMPORTS = set("socket socketpair connect shutdown send sendmsg recv recvmsg getaddrinfo".split())


def packages():
    """{id: (package, features)} of everything the app is built from, on all systems."""
    found = {}
    for target in TARGETS:
        command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target]
        data = json.loads(subprocess.run(command, stdout=subprocess.PIPE, check=True).stdout)
        by_id = {package["id"]: package for package in data["packages"]}
        nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
        todo = [i for i, package in by_id.items() if package["name"] == "storyloom"]
        seen = set(todo)
        while todo:
            node = nodes[todo.pop()]
            _, features = found.setdefault(node["id"], (by_id[node["id"]], set()))
            features.update(node["features"])
            for dependency in node["deps"]:
                shipped = any(kind["kind"] != "dev" for kind in dependency["dep_kinds"])
                if shipped and dependency["pkg"] not in seen:
                    seen.add(dependency["pkg"])
                    todo.append(dependency["pkg"])
    return found


def network_words(folder):
    """The places in the source of a crate with words of NETWORK, outside of comments."""
    places = []
    for path, folders, files in os.walk(folder):
        folders[:] = [f for f in folders if f not in ("tests", "test", "benches", "examples", "target")]
        for file in files:
            if not file.endswith((".rs", ".c", ".h", ".m", ".cpp")):
                continue
            name = os.path.join(path, file)
            with open(name, "rb") as source:
                text = source.read()
            if not NETWORK.search(text):
                continue
            for number, line in enumerate(text.splitlines(), 1):
                word = NETWORK.search(line)
                if word and not line.lstrip().startswith(b"//"):
                    places.append(f"{os.path.relpath(name, folder)}:{number} {word.group().decode()}")
    return places


def look_at_crates():
    problems = []
    found = sorted(packages().values(), key=lambda p: (p[0]["name"], p[0]["version"]))
    with Pool(min(4, os.cpu_count() or 1)) as pool:
        folders = [os.path.dirname(package["manifest_path"]) for package, _ in found]
        places = pool.map(network_words, folders, 4)
    used = set()
    for (package, features), where in zip(found, places):
        name = f"{package['name']} {package['version']}"
        if package["links"] and package["links"] not in LIBRARIES:
            problems.append(f"{name} links the system library {package['links']}")
        if not where:
            continue
        if package["name"] not in ALLOWED:
            problems.append(f"{name} may use a network:\n    " + "\n    ".join(where[:8]))
            continue
        used.add(package["name"])
        wrong = features.intersection(ALLOWED[package["name"]][1])
        if wrong:
            problems.append(f"{name} has the features {', '.join(sorted(wrong))} switched on")
    # StoryLoom's own code: only the guard.
    for (package, _), where in zip(found, places):
        if package["name"] == "storyloom":
            problems += [f"storyloom: {w}" for w in where if not w.startswith(os.path.join("src", "guard.rs"))]
    for name in sorted(ALLOWED.keys() - used):
        problems.append(f"{name} needs no exception any more; remove it from ALLOWED")
    print(f"{len(found)} crates looked at, {len(used)} with a reason to name sockets")
    return problems


def look_at_program(program):
    """The functions the finished Linux program imports."""
    run = subprocess.run(["nm", "-D", "--undefined-only", program], stdout=subprocess.PIPE, text=True, check=True)
    names = {line.split()[-1].split("@")[0] for line in run.stdout.splitlines() if line.strip()}
    if len(names) < 50:
        return [f"{program} does not look like StoryLoom: it imports {len(names)} functions"]
    print(f"{program} imports {', '.join(sorted(names & SOCKETS))}")
    return [f"{program} imports {name}" for name in sorted(names & SOCKETS - IMPORTS)]


if __name__ == "__main__":
    problems = look_at_crates()
    for program in sys.argv[1:]:
        problems += look_at_program(program)
    if problems:
        sys.exit("\nStoryLoom must stay offline (rule 1 of AGENTS.md):\n  " + "\n  ".join(problems))
    print("StoryLoom is offline.")
