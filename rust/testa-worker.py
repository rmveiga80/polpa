#!/usr/bin/env python3
"""Converte arquivos pelo processo de conversao, como a janela faz. Uso: testa-worker.py PROGRAMA PASTA_DOS_RECURSOS ARQUIVO..."""
import json, os, platform, subprocess, sys
prog, rec, *arqs = map(os.path.abspath, sys.argv[1:])
lib = {"Windows": "onnxruntime.dll", "Darwin": "libonnxruntime.dylib"}.get(platform.system(), "libonnxruntime.so")
amb = {"ORT_DYLIB_PATH": os.path.join(rec, ".models", "onnxruntime", lib), "DOCLING_RS_EP": "cpu"} | dict(os.environ)
pedidos = [{"arq": a, "ocr": o} for a in arqs for o in (("auto", "sim") if a.endswith(".pdf") else ("auto",))]
r = subprocess.run([prog, "--worker"], cwd=rec, env=amb, input="".join(json.dumps(p) + "\n" for p in pedidos).encode(), stdout=subprocess.PIPE, timeout=300)
fins = [v for v in map(json.loads, r.stdout.splitlines()) if "feitas" not in v]
for p, v in zip(pedidos, fins): print(p, "\n", v.get("md", v)[:700] if "md" in v else v, flush=True)
assert len(fins) == len(pedidos) and all("md" in v for v in fins), f"codigo {r.returncode}"
