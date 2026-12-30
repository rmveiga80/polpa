#!/usr/bin/env python3
"""Junta fonte/ num arquivo so: pdf_para_md.py. Rode depois de editar qualquer coisa em fonte/."""
import base64
from pathlib import Path
R = Path(__file__).resolve().parent
F = R / "fonte"
pagina = (F / "pagina.html").read_text(encoding="utf-8")
assert '"""' not in pagina
fontes = "".join(f'    "{f.name}": "{base64.b64encode(f.read_bytes()).decode()}",\n' for f in sorted((F / "fontes").glob("*.woff2")))
s = (F / "app.py").read_text(encoding="utf-8").replace("@@PAGINA@@", pagina).replace("@@FONTES@@", fontes)
compile(s, "pdf_para_md.py", "exec")
(R / "pdf_para_md.py").write_text(s, encoding="utf-8")
print("pdf_para_md.py montado:", len(s) // 1024, "KB")
