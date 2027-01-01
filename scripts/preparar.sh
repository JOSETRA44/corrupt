#!/bin/sh
# Linux (x86-64): descarga DuckDB y PDFium y verifica su SHA-256 antes de usarlos, como scripts/preparar.ps1 en Windows.
# El OCR de escaneados usa Tesseract con español, si está instalado (p. ej. apt install tesseract-ocr tesseract-ocr-spa).
set -eu
vendor="$(dirname "$0")/../vendor"
instalar() { # nombre, archivo que deja, url, sha256
  dir="$vendor/$1"
  if [ -f "$dir/$2" ]; then echo "$1: ya instalado"; return; fi
  mkdir -p "$dir"
  curl -sSLf -o "$dir/descarga.tgz" "$3"
  real="$(sha256sum "$dir/descarga.tgz" | cut -d' ' -f1)"
  if [ "$real" != "$4" ]; then rm -f "$dir/descarga.tgz"; echo "$1: SHA-256 inesperado ($real)" >&2; exit 1; fi
  tar --no-same-owner -xzf "$dir/descarga.tgz" -C "$dir"
  rm -f "$dir/descarga.tgz"
  echo "$1: instalado y verificado"
}
instalar duckdb libduckdb.so 'https://github.com/duckdb/duckdb/releases/download/v2.0.1/duckdb-shared-libs-linux-amd64.tar.gz' \
  e25502612fed533a243b61f23a2a574daad030e7e88906222a5f0ab30d06769e
instalar pdfium lib/libpdfium.so 'https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F8230/pdfium-linux-x64.tgz' \
  c6574db9540041abed514ec5ab51a764a281b9c36bee764b81397ac39ead63a8
