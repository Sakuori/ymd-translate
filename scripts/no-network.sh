#!/usr/bin/env bash
# The program must not be able to use the network. Its own code doesn't, and a library only gets
# in after somebody looks at it and adds it here.
set -euo pipefail

known='allocator-api2 equivalent foldhash fxtranslate hashbrown itoa libc memchr memmap2
proc-macro2 quote serde serde_core serde_derive serde_json syn unicode-ident whatlang
ymd-translate zmij'
tree=$(cargo tree --locked --target all --edges normal --prefix none | tr -d '\r' | cut -d' ' -f1)
if grep -vxF "$(tr ' ' '\n' <<<"$known")" <<<"$tree" | sort -u | grep .; then
  echo "look at whether these libraries use the network, and add them to $0" >&2
  exit 1
fi
if grep -rnE 'std::net|TcpStream|UdpSocket' src; then
  echo "the program uses the network" >&2
  exit 1
fi
