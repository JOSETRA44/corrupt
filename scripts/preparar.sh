#!/bin/sh
# Linux (x86-64): descarga DuckDB y verifica su SHA-256 antes de usarlo. Es lo que hace scripts/preparar.ps1 en Windows.
# PDFium no se descarga aquí: `corrup documento` lo necesita, `sync` y `analizar` no.
set -eu
vendor="$(dirname "$0")/../vendor/duckdb"
url='https://github.com/duckdb/duckdb/releases/download/v2.0.1/duckdb-shared-libs-linux-amd64.tar.gz'
sha='e25502612fed533a243b61f23a2a574daad030e7e88906222a5f0ab30d06769e'
if [ -f "$vendor/libduckdb.so" ]; then echo 'duckdb: ya instalado'; exit 0; fi
mkdir -p "$vendor"
curl -sSLf -o "$vendor/descarga.tgz" "$url"
real="$(sha256sum "$vendor/descarga.tgz" | cut -d' ' -f1)"
if [ "$real" != "$sha" ]; then rm -f "$vendor/descarga.tgz"; echo "duckdb: SHA-256 inesperado ($real)" >&2; exit 1; fi
tar -xzf "$vendor/descarga.tgz" -C "$vendor"
rm -f "$vendor/descarga.tgz"
echo 'duckdb: instalado y verificado'
