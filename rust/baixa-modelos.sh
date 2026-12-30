#!/bin/sh
# Baixa os modelos do Docling e o ONNX Runtime deste sistema para modelos/, conferindo cada arquivo. Nada disso vai para o git.
set -e
cd "$(dirname "$0")"
confere() { if command -v sha256sum >/dev/null; then sha256sum -c "$@"; else shasum -a 256 -c "$@"; fi; }
mkdir -p modelos/tableformer modelos/onnxruntime
M=https://github.com/docling-project/docling.rs/releases/download
while read -r _ f; do
  [ -s "modelos/$f" ] || curl -fL -sS --retry 3 -o "modelos/$f" "$M/models-v1/$(basename "$f")"
done < modelos.sha256
(cd modelos && confere ../modelos.sha256)
curl -fsSL -o modelos/LICENCAS-MODELOS.md https://raw.githubusercontent.com/docling-project/docling.rs/HEAD/docs/MODELS_NOTICE.md
V=1.31.0
case $(uname -s) in
  Linux) T=linux-x64 X=tgz L=libonnxruntime.so S=cc5c72baf5ae5c8238a6841f0897227be2d02826b9cf98eaf02fdefaeeb03a57 ;;
  Darwin) T=osx-arm64 X=tgz L=libonnxruntime.dylib S=1031b36dd3bdaa8d976a6130d9cf2a05e9be320b93ae804f8427b91dc3432afc ;;
  *) T=win-x64 X=zip L=onnxruntime.dll S=3958d8a44984160692c1b4ffd0de3cb48f8c39f9d34bb31e433db06e30b82195 ;;
esac
[ -s modelos/onnxruntime/$L ] && exit
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
curl -fsSL --retry 3 -o "$D/o.$X" "https://github.com/microsoft/onnxruntime/releases/download/v$V/onnxruntime-$T-$V.$X"
(cd "$D" && echo "$S  o.$X" | confere -)
if [ $X = zip ]; then (cd "$D" && /c/Windows/System32/tar.exe -xf o.zip); else tar xzf "$D/o.tgz" -C "$D"; fi
cp "$D/onnxruntime-$T-$V/LICENSE" "$D/onnxruntime-$T-$V/ThirdPartyNotices.txt" modelos/onnxruntime/
cp -L "$D/onnxruntime-$T-$V/lib/$L" modelos/onnxruntime/
