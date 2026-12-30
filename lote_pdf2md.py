#!/usr/bin/env python3
"""Converte em lote uma biblioteca de PDFs para Markdown com o Docling.

  python3 lote_pdf2md.py --contar      so mostra o que existe, sem converter
  python3 lote_pdf2md.py --teste 3     converte 3 PDFs
  python3 lote_pdf2md.py               converte tudo (rode de novo para retomar)

Os PDFs nunca sao alterados. Os .md vao para uma pasta separada, com as mesmas subpastas.
"""
import argparse, csv, os, shutil, subprocess, sys, tempfile, time
from collections import Counter
from pathlib import Path


def acha_docling():
    """A pasta onde este arquivo esta, ou a Docling dentro dela."""
    aqui = Path(__file__).resolve().parent
    for d in (aqui, aqui / "Docling", aqui / "docling"):
        if (d / "venv/bin/python").exists():
            return d
    return aqui / "Docling"


DOCLING = acha_docling()
p = argparse.ArgumentParser()
p.add_argument("--origem", type=Path, default=None)
p.add_argument("--destino", type=Path, default=None)
p.add_argument("--docling", type=Path, default=DOCLING)
p.add_argument("--contar", action="store_true")
p.add_argument("--teste", type=int, default=0)
p.add_argument("--limite-min", type=int, default=180, help="tempo maximo por PDF, em minutos")
a = p.parse_args()

PY = a.docling / "venv/bin/python"
if not PY.exists():
    sys.exit(f"ERRO: Docling nao encontrado em {a.docling}. Rode antes o instalar_docling.sh")
if Path(sys.prefix).resolve() != (a.docling / "venv").resolve():
    os.execv(PY, [str(PY), os.path.abspath(__file__), *sys.argv[1:]])

import pypdfium2

origem = (a.origem or a.docling / "TEXTOS - MONTAGEM").resolve()
destino = (a.destino or origem.with_name(origem.name + " - MD")).resolve()
if not origem.is_dir():
    sys.exit(f"ERRO: pasta nao encontrada: {origem}")
if destino == origem:
    sys.exit("ERRO: o destino precisa ser diferente da origem")

pdfs, outros = [], Counter()
for raiz, dirs, nomes in os.walk(origem):
    dirs[:] = [d for d in dirs if not d.startswith(".") and (Path(raiz) / d) != destino]
    for n in nomes:
        if n.startswith("."):
            continue
        f = Path(raiz) / n
        if f.suffix.lower() == ".pdf":
            pdfs.append(f)
        else:
            outros[f.suffix.lower() or "(sem extensao)"] += 1
pdfs.sort(key=lambda f: (f.stat().st_size, str(f)))  # menores primeiro

def alvo(f):
    # mantem o nome inteiro (livro.pdf.md) para nunca misturar arquivos parecidos
    return destino / f.relative_to(origem).parent / (f.name + ".md")

pend = [f for f in pdfs if not alvo(f).exists()]
print(f"PDFs: {len(pdfs)} | ja convertidos: {len(pdfs) - len(pend)} | faltam: {len(pend)}")
if outros:
    print("Outros arquivos (ignorados):", ", ".join(f"{k} {v}" for k, v in outros.most_common()))

def analisa(f):
    """(paginas, precisa_ocr): sem texto na maioria das paginas amostradas = escaneado."""
    d = pypdfium2.PdfDocument(str(f))
    try:
        n = len(d)
        amostra = sorted({int(i * (n - 1) / 9) for i in range(10)}) if n > 10 else range(n)
        com = [len(d[i].get_textpage().get_text_range().strip()) > 100 for i in amostra]
        return n, sum(com) < len(com) / 2
    finally:
        d.close()

if a.contar:
    pag = ocr = pag_ocr = ruins = vistos = 0
    try:
        for k, f in enumerate(pend, 1):
            print(f"\r\033[K[{k}/{len(pend)}] {f.name[:60]}", end="", flush=True)
            try:
                n, e = analisa(f)
                pag += n; ocr += e; pag_ocr += n * e
            except Exception as x:
                ruins += 1; print(f"\r\033[K  nao abre: {f.relative_to(origem)} ({x})")
            vistos = k
    except KeyboardInterrupt:
        print("\nInterrompido: resultado parcial.", end="")
    print(f"\r\033[K\nPDFs analisados: {vistos} de {len(pend)}\nPaginas: {pag}"
          f"\nEscaneados (OCR, lentos): {ocr} PDFs, {pag_ocr} paginas\nCom problema: {ruins}")
    sys.exit()

if a.teste:
    pend = pend[: a.teste]
tmp = a.docling / "cache/tmp"
tmp.mkdir(parents=True, exist_ok=True)
destino.mkdir(parents=True, exist_ok=True)
env = dict(os.environ, HF_HOME=str(a.docling / "cache/huggingface"), TMPDIR=str(tmp))
log = destino / "_relatorio.csv"
novo = not log.exists()
ok = falhas = 0

def converte(f, saida, extra):
    with open(destino / "_ultimo_erro.log", "ab") as lg:
        lg.write(f"\n===== {f} {extra}\n".encode()); lg.flush()
        return subprocess.run(
            [str(PY), str(a.docling / "venv/bin/docling"), str(f), "--from", "pdf", "--to", "md",
             "--image-export-mode", "placeholder", "--output", str(saida), *extra],
            env=env, stdout=lg, stderr=lg, timeout=a.limite_min * 60).returncode

with open(log, "a", newline="", encoding="utf-8") as fh:
    w = csv.writer(fh)
    if novo:
        w.writerow(["arquivo", "situacao", "paginas", "ocr", "segundos", "detalhe"])
    try:
        for i, f in enumerate(pend, 1):
            rel, t0, n, ocr, det = f.relative_to(origem), time.time(), "", "", ""
            print(f"[{i}/{len(pend)}] {rel}", end=" ... ", flush=True)
            (destino / "_ultimo_erro.log").unlink(missing_ok=True)
            with tempfile.TemporaryDirectory(dir=tmp) as td:
                try:
                    n, ocr = analisa(f)
                    base = [] if ocr else ["--no-ocr"]
                    feito = []
                    for extra in (base, base + ["--device", "cpu"]):  # 2a tentativa sem placa de video
                        converte(f, td, extra)
                        feito = [m for m in Path(td).rglob("*.md") if m.stat().st_size > 0]
                        if feito:
                            break
                    if not feito:
                        raise RuntimeError("o Docling nao gerou texto")
                    dst = alvo(f)
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    parcial = dst.with_name(dst.name + ".parcial")
                    shutil.copyfile(feito[0], parcial)
                    parcial.replace(dst)
                    ok += 1; sit = "ok"
                except subprocess.TimeoutExpired:
                    falhas += 1; sit, det = "falha", "tempo esgotado"
                except Exception as x:
                    falhas += 1; sit, det = "falha", str(x)
            if sit == "falha" and (destino / "_ultimo_erro.log").exists():
                with open(destino / "_erros.log", "ab") as e:
                    e.write((destino / "_ultimo_erro.log").read_bytes())
            s = round(time.time() - t0)
            w.writerow([rel, sit, n, "sim" if ocr else "nao", s, det]); fh.flush()
            print(f"{sit} ({n} pag, {'OCR, ' if ocr else ''}{s}s) {det}")
    except KeyboardInterrupt:
        print("\nInterrompido. Rode o mesmo comando para continuar de onde parou.")
(destino / "_ultimo_erro.log").unlink(missing_ok=True)
print(f"\nConvertidos agora: {ok} | falhas: {falhas}\nPasta: {destino}\nRelatorio: {log}")
