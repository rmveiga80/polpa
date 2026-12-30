#!/usr/bin/env python3
"""Gera licencas.txt com as licencas de tudo o que vai no Polpa, a partir do Cargo.lock e de modelos/.
Rode de novo sempre que o Cargo.lock mudar."""
import json, subprocess
from pathlib import Path
R = Path(__file__).resolve().parent
NOMES = ("LICEN", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE", "PATENTS")
le = lambda p: p.read_text(encoding="utf-8", errors="replace").strip()
pacotes = [p for p in json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=R, check=True, capture_output=True, text=True).stdout)["packages"] if p["name"] != "polpa"]
arquivos = lambda p: sorted(f for f in Path(p["manifest_path"]).parent.iterdir() if f.is_file() and f.name.upper().startswith(NOMES))
textos, sem = {}, []  # texto -> quem usa
for p in sorted(pacotes, key=lambda p: (p["name"], p["version"])):
    quem = f'{p["name"]} {p["version"]}'
    fs = arquivos(p)
    if p["name"].split("-")[0] == "docling":
        textos.setdefault(le(R / "licencas/docling.rs-LICENSE.txt"), []).append(quem)
        for f in sorted((Path(p["manifest_path"]).parent / "data").rglob("*LICENSE*")):  # tabelas da Adobe
            textos.setdefault(le(f), []).append(f"{quem}, {f.parent.name}")
    elif not fs:
        sem.append(p)
    for f in fs:
        textos.setdefault(le(f), []).append(quem)
def bloco(titulo, texto):
    return f"{'=' * 80}\n{titulo}\n{'=' * 80}\n\n{texto}\n\n"
def texto_de(nome):
    return next(le(f) for p in pacotes if p["name"] == nome for f in arquivos(p))
s = bloco("Polpa", le(R / "../NOTICE") + "\n\n" + le(R / "../LICENSE"))
s += bloco("Docling, de onde vêm os modelos e o método de conversão", le(R / "licencas/docling-LICENSE.txt"))
s += bloco("Modelos: página, tabela e OCR (o Polpa inclui só os de layout, TableFormer e PP-OCRv6)", le(R / "licencas/modelos-NOTICE.md"))
s += bloco("CDLA-Permissive-2.0, licença do modelo de tabelas", texto_de("webpki-roots"))
s += bloco("Fonte Familjen Grotesk", le(R / "../fonte/fontes/LICENCA-familjen.txt")) + bloco("Fonte Literata", le(R / "../fonte/fontes/LICENCA-literata.txt"))
s += bloco("Bibliotecas em Rust", "\n".join(f'{p["name"]} {p["version"]}: {p["license"] or "ver o arquivo de licença"}. {p["repository"] or "https://crates.io/crates/" + p["name"]}' for p in pacotes)
           + "\n\nO código de cada uma, incluídas as de licença MPL-2.0, está em https://crates.io, na versão indicada.")
s += bloco("Bibliotecas cujo pacote não traz o arquivo de licença", "\n".join(f'{p["name"]} {p["version"]}: {p["license"]}. Autores: {", ".join(p["authors"]) or "ver o repositório"}' for p in sem)
           + "\n\nTexto da licença MPL-2.0:\n\n" + texto_de("cssparser") + "\n\nTexto da licença MIT:\n\n" + le(R / "licencas/docling.rs-LICENSE.txt").split("\n\n", 2)[2]
           + "\n\nTexto da licença BSD-3-Clause:\n\n" + texto_de("alloc-no-stdlib"))
for t, quem in textos.items():
    s += bloco(", ".join(quem), t)
s += bloco("ONNX Runtime", le(R / "modelos/onnxruntime/LICENSE") + "\n\n" + le(R / "modelos/onnxruntime/ThirdPartyNotices.txt"))
(R / "licencas.txt").write_text(s, encoding="utf-8")
print(len(pacotes), "bibliotecas,", len(sem), "sem arquivo de licença,", len(textos), "textos,", len(s) // 1024, "KB")
