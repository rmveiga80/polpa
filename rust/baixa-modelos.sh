#!/bin/sh
# Baixa os modelos do Docling e o ONNX Runtime para modelos/, conferindo cada arquivo. Nada disso vai para o git.
set -e
cd "$(dirname "$0")"
mkdir -p modelos/tableformer modelos/onnxruntime
M=https://github.com/docling-project/docling.rs/releases/download
while read -r _ f; do
  [ -s "modelos/$f" ] || curl -fL -sS --retry 3 -o "modelos/$f" "$M/models-v1/$(basename "$f")"
done < modelos.sha256
(cd modelos && sha256sum -c ../modelos.sha256)
curl -fsSL -o modelos/LICENCAS-MODELOS.md https://raw.githubusercontent.com/docling-project/docling.rs/HEAD/docs/MODELS_NOTICE.md
# shortcut: so Linux x64; incluir win-x64 e osx-arm64 na etapa de Windows e Mac
V=1.31.0; T=onnxruntime-linux-x64-$V
[ -s modelos/onnxruntime/libonnxruntime.so ] && exit
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
curl -fsSL --retry 3 -o "$D/o.tgz" "https://github.com/microsoft/onnxruntime/releases/download/v$V/$T.tgz"
echo "cc5c72baf5ae5c8238a6841f0897227be2d02826b9cf98eaf02fdefaeeb03a57  $D/o.tgz" | sha256sum -c
tar xzf "$D/o.tgz" -C "$D"
cp "$D/$T/LICENSE" "$D/$T/ThirdPartyNotices.txt" modelos/onnxruntime/
cp -L "$D/$T/lib/libonnxruntime.so" modelos/onnxruntime/
