#!/usr/bin/env bash
# The program must not be able to use the network: no library that opens connections gets in.
set -euo pipefail

tree=$(cargo tree --locked --target all --edges normal --prefix none | cut -d' ' -f1 | sort -u)
if grep -xE 'ureq|rustls|native-tls|openssl|reqwest|hyper|curl|socket2|mio|tokio|async-std|quinn|h2' <<<"$tree"; then
  echo "these libraries use the network" >&2
  exit 1
fi
