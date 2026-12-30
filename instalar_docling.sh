#!/usr/bin/env bash
# Instala o Docling (PDF -> Markdown) num ambiente isolado. Nao usa sudo e nao altera outros arquivos.
# Uso: bash instalar_docling.sh ["/pasta/do/disco"]
set -euo pipefail
DISCO="${1:-$HOME}"
D="$DISCO/Docling"
if [ ! -d "$D" ] && [ -d "$DISCO/docling" ]; then D="$DISCO/docling"; fi
AQUI="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
erro() { echo "ERRO: $*" >&2; exit 1; }

[ -d "$DISCO" ] || erro "disco nao encontrado: $DISCO (ele esta montado?)"
[ -w "$DISCO" ] || erro "sem permissao de escrita em: $DISCO"
python3 -c 'import sys; sys.exit(sys.version_info < (3,10))' || erro "e preciso Python 3.10 ou mais novo"
python3 -c 'import ensurepip, venv' 2>/dev/null || erro "falta o venv. Rode: sudo apt install python3-venv"
[ "$(df -Pk "$DISCO" | awk 'NR==2{print $4}')" -gt 15000000 ] || erro "menos de 15 GB livres no disco"

mkdir -p "$D/cache/tmp"
# O disco precisa aceitar links e programas executaveis
T="$D/cache/tmp/teste"
printf '#!/bin/sh\nexit 0\n' > "$T"; chmod +x "$T" 2>/dev/null || true
"$T" 2>/dev/null || erro "este disco esta montado sem permissao para executar programas"
ln -sf "$T" "$T.link" 2>/dev/null || erro "este disco nao aceita links simbolicos"
rm -f "$T" "$T.link"

export PIP_CACHE_DIR="$D/cache/pip" TMPDIR="$D/cache/tmp"
echo "Instalando em: $D (alguns GB, pode demorar)"
python3 -m venv "$D/venv"
"$D/venv/bin/python" -m pip install --upgrade pip
"$D/venv/bin/python" -m pip install docling==2.159.2 onnxruntime==1.32.0  # iguais as do requirements.txt
rm -rf "$D/cache/pip"

cat > "$D/pdf2md.sh" <<'FIM'
#!/usr/bin/env bash
# Uso: bash pdf2md.sh arquivo.pdf   ou   bash pdf2md.sh pasta/
# Salva os .md na subpasta "md", ao lado dos PDFs. Os PDFs nao sao alterados.
set -euo pipefail
D="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
[ $# -ge 1 ] || { echo "Uso: bash pdf2md.sh arquivo.pdf | pasta [opcoes do docling]"; exit 1; }
ALVO="$1"; shift
export HF_HOME="$D/cache/huggingface" TMPDIR="$D/cache/tmp"
if [ -d "$ALVO" ]; then
  SAIDA="${ALVO%/}/md"
  mapfile -d '' ARQ < <(find "$ALVO" -maxdepth 1 -type f -iname '*.pdf' -print0)
elif [ -f "$ALVO" ]; then
  SAIDA="$(dirname "$ALVO")/md"; ARQ=("$ALVO")
else
  echo "Nao encontrei: $ALVO" >&2; exit 1
fi
[ ${#ARQ[@]} -gt 0 ] || { echo "Nenhum PDF em: $ALVO" >&2; exit 1; }
"$D/venv/bin/python" "$D/venv/bin/docling" "${ARQ[@]}" --from pdf --to md \
  --image-export-mode placeholder --output "$SAIDA" "$@"
echo "Pronto: $SAIDA"
FIM
"$D/venv/bin/python" "$D/venv/bin/docling" --version
echo
for f in pdf_para_md.py lote_pdf2md.py; do
  if [ -f "$AQUI/$f" ] && [ "$AQUI" != "$(cd "$D" && pwd)" ]; then cp "$AQUI/$f" "$D/"; fi
done
if [ -f "$D/pdf_para_md.py" ]; then "$D/venv/bin/python" "$D/pdf_para_md.py" --atalho; fi
echo "Instalado em: $D. Para converter pelo terminal:"
echo "bash \"$D/pdf2md.sh\" \"/caminho/arquivo.pdf\""
