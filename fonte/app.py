#!/usr/bin/env python3
"""PDF, DOCX e EPUB para .md: interface local para o Docling. Nenhum documento sai deste computador.

  python3 pdf_para_md.py            abre a interface
  python3 pdf_para_md.py --atalho   cria o atalho no menu e na area de trabalho
"""
import argparse, base64, hashlib, hmac, json, os, queue, re, secrets, shutil, subprocess, sys, threading, time, urllib.request, uuid, webbrowser
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, unquote, urlparse

def acha_docling():
    """A pasta onde este arquivo esta, ou a Docling dentro dela."""
    aqui = Path(__file__).resolve().parent
    for d in (aqui, aqui / "Docling", aqui / "docling"):
        if (d / "venv/bin/python").exists():
            return d
    return aqui / "Docling"


ap = argparse.ArgumentParser()
ap.add_argument("--docling", type=Path, default=acha_docling())
ap.add_argument("--porta", type=int, default=8765)
ap.add_argument("--atalho", action="store_true")
ap.add_argument("--nao-abrir", action="store_true")
ap.add_argument("--worker", action="store_true", help=argparse.SUPPRESS)
A = ap.parse_args()

PY = A.docling / "venv/bin/python"
if not PY.exists():
    sys.exit(f"ERRO: Docling nao encontrado em {A.docling}. Rode antes o instalar_docling.sh")
AQUI = os.path.abspath(__file__)
if Path(sys.prefix).resolve() != (A.docling / "venv").resolve():
    os.execv(PY, [str(PY), AQUI, *sys.argv[1:]])

VERSAO = hashlib.sha1(Path(AQUI).read_bytes()).hexdigest()[:10]
TIPOS = (".pdf", ".docx", ".epub")
TMP = A.docling / "cache/tmp"
ENTRADA = A.docling / "cache/interface"
SAIDA = A.docling / "CONVERTIDOS"
HISTORICO = A.docling / "historico_tokens.jsonl"
COTACAO = A.docling / "cotacao.json"


# ---------------------------------------------------------------- processo que converte
def worker():
    canal = os.fdopen(os.dup(1), "w", encoding="utf-8")
    os.dup2(2, 1)  # mensagens das bibliotecas nao se misturam com o canal

    def diz(**k):
        canal.write(json.dumps(k) + "\n"); canal.flush()

    import pypdfium2, zipfile
    prontos = {}

    def conversor(ocr, forcar, cpu):
        ch = (ocr, forcar, cpu)
        if ch not in prontos:
            from docling.datamodel.accelerator_options import AcceleratorOptions
            from docling.datamodel.base_models import InputFormat
            from docling.datamodel.pipeline_options import PdfPipelineOptions
            from docling.document_converter import DocumentConverter, PdfFormatOption
            o = PdfPipelineOptions()
            o.do_ocr = ocr
            if forcar:
                o.ocr_options.force_full_page_ocr = True
            o.accelerator_options = AcceleratorOptions(device="cpu" if cpu else "auto")
            prontos.clear()  # um conversor por vez, para poupar memoria
            prontos[ch] = DocumentConverter(format_options={InputFormat.PDF: PdfFormatOption(pipeline_options=o)})
        return prontos[ch]

    def examina(arq):
        """Paginas e se tem texto de verdade (senao e escaneado), por amostra."""
        d = pypdfium2.PdfDocument(arq)
        n = len(d)
        am = sorted({int(i * (n - 1) / 9) for i in range(10)}) if n > 10 else range(n)
        com = [len(d[i].get_textpage().get_text_range().strip()) > 100 for i in am]
        d.close()
        return n, sum(com) < len(com) / 2

    for linha in sys.stdin:
        t = json.loads(linha)
        try:
            if "contar" in t:  # so para o historico: nao converte
                n, esc = examina(t["contar"])
                diz(paginas=n, escaneado=esc); continue
            if not t["pdf"].lower().endswith(".pdf"):  # DOCX e EPUB: sem paginas nem OCR
                try:
                    with zipfile.ZipFile(t["pdf"]) as z:
                        nomes = set(z.namelist())
                except Exception:
                    diz(erro="nao_abre"); continue
                if nomes & {"META-INF/rights.xml", "META-INF/sinf.xml"}:
                    diz(erro="drm"); continue
                diz(paginas=None, ocr=False)
                c = next(iter(prontos.values()), None) or conversor(False, False, False)
                r = c.convert(t["pdf"])
                md = r.document.export_to_markdown()
                if not md.replace("<!-- image -->", "").strip():
                    diz(erro="vazio"); continue
                Path(t["md"]).write_text(md, encoding="utf-8")
                diz(ok=True, parcial=r.status.name != "SUCCESS"); continue
            try:
                n, esc = examina(t["pdf"])
            except Exception as x:
                diz(erro="senha" if "assword" in str(x) else "nao_abre"); continue
            ocr = {"auto": esc, "sim": True, "nao": False}[t["ocr"]]
            diz(paginas=n, ocr=ocr, escaneado=esc)
            forcar = t["ocr"] == "sim"
            try:
                r = conversor(ocr, forcar, False).convert(t["pdf"])
            except Exception as x:
                print("tentando sem placa de video:", x, file=sys.stderr)
                r = conversor(ocr, forcar, True).convert(t["pdf"])
            md = r.document.export_to_markdown()
            if not md.replace("<!-- image -->", "").strip():
                diz(erro="vazio"); continue
            Path(t["md"]).write_text(md, encoding="utf-8")
            diz(ok=True, parcial=r.status.name != "SUCCESS")
        except Exception as x:
            diz(erro="falha", detalhe=str(x)[:300])


if A.worker:
    worker()
    sys.exit()

CASA = Path.home() / ".local/share/pdf-para-md"
ICONE = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128.0 128" role="img" aria-label="Polpa"><path fill="#ffc62e" d="M38 6H98a12 12 0 0 1 12 12V99z"/><path fill="#46558f" d="M30 6H38L110 99V110a12 12 0 0 1-12 12H30a12 12 0 0 1-12-12V18a12 12 0 0 1 12-12z"/><path fill="#d3dbf3" d="M38 6L23 64.1Q20 75.7 31.6 78.7L110 99z"/></svg>
"""


def cria_atalho():
    CASA.mkdir(parents=True, exist_ok=True)
    (CASA / "polpa.svg").write_text(ICONE)
    c = lambda x: "'" + str(x).replace("'", "'\\''") + "'"
    abrir = CASA / "abrir.sh"
    abrir.write_text(f"""#!/bin/sh
APP={c(AQUI)}
avisa() {{ notify-send -i {c(CASA / "polpa.svg")} "Polpa" "$1" 2>/dev/null || xmessage "$1"; exit 1; }}
[ -f "$APP" ] || avisa "Não encontrei o programa. Abra o disco no gerenciador de arquivos e tente de novo."
python3 "$APP" --docling {c(A.docling)} > {c(CASA / "abrir.log")} 2>&1 || avisa "O programa parou com erro. Veja {CASA}/abrir.log"
""")
    abrir.chmod(0o755)
    q = lambda x: '"' + str(x).replace("%", "%%") + '"'
    texto = ("[Desktop Entry]\nType=Application\nName=Polpa\nComment=Converte PDF, DOCX e EPUB em Markdown\n"
             f"Exec={q(abrir)}\nIcon={CASA / 'polpa.svg'}\nTerminal=false\nCategories=Office;Utility;\nStartupWMClass=PDFparaMD\n")
    menu = Path.home() / ".local/share/applications"
    menu.mkdir(parents=True, exist_ok=True)
    try:
        mesa = Path(subprocess.run(["xdg-user-dir", "DESKTOP"], capture_output=True, text=True).stdout.strip() or "/x")
    except OSError:
        mesa = Path.home() / "Desktop"
    onde, destinos = ["no menu"], [menu]
    if mesa.is_dir() and mesa != Path.home():
        destinos.append(mesa); onde.append("na área de trabalho")
    for d in destinos:
        f = d / "pdf-para-md.desktop"
        f.write_text(texto); f.chmod(0o755)
    print(f'Atalho "Polpa" criado {" e ".join(onde)}.')


def abre_janela(url):
    """Janela propria, sem abas, se houver Chrome ou parecido; senao, o navegador padrao."""
    for n in ("google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "brave-browser", "microsoft-edge"):
        if shutil.which(n):
            CASA.mkdir(parents=True, exist_ok=True)
            subprocess.Popen([n, f"--app={url}", "--class=PDFparaMD", f"--user-data-dir={CASA / 'janela'}", "--no-first-run",
                              "--no-default-browser-check", "--window-size=1280,860"],
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
            return
    webbrowser.open(url)


if A.atalho:
    cria_atalho()
    sys.exit()

# ---------------------------------------------------------------- fila
TRAVA = threading.RLock()
CHEGOU = threading.Condition(TRAVA)
FILA, TOKEN = [], secrets.token_urlsafe(24)
proc = None
ENV = dict(os.environ, HF_HOME=str(A.docling / "cache/huggingface"), TMPDIR=str(TMP))


# ---------------------------------------------------------------- tokens poupados
# Num PDF, o Claude recebe de cada pagina o texto e uma imagem; o .md dispensa a imagem.
#   https://platform.claude.com/docs/en/build-with-claude/pdf-support
# 1.560 e o custo de uma imagem de pagina na resolucao padrao; modelos novos podem gastar mais.
IMAGEM_PAGINA, LETRAS_TOKEN = 1560, 3.5
SESSAO, HIST, CONTADOS, A_CONTAR = int(time.time()), [], set(), queue.Queue()


def poupados(paginas, escaneado, letras):
    if not paginas:
        return 0  # DOCX e EPUB ja iriam so como texto
    # escaneado: o PDF iria so como imagem, entao o texto do .md e custo novo
    return max(0, round(paginas * IMAGEM_PAGINA - (letras / LETRAS_TOKEN if escaneado else 0)))


def chave(nome, tam):
    return f"{limpa_nome(nome.split('/')[-1])}|{tam}"


def le_historico():
    try:
        linhas = HISTORICO.read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError:
        return
    for l in linhas:
        try:
            r = json.loads(l)
            r = dict(sessao=int(r["sessao"]), chave=str(r["chave"]), paginas=int(r["paginas"] or 0), tokens=int(r["tokens"]))
        except (ValueError, KeyError, TypeError):
            continue  # linha cortada por queda de energia
        if (r["sessao"], r["chave"]) not in CONTADOS:
            CONTADOS.add((r["sessao"], r["chave"])); HIST.append(r)


def registra(sessao, ch, paginas, tokens):
    """Um arquivo aparece uma vez em cada sessao, e uma vez so no total. sessao 0: antes do contador."""
    with TRAVA:
        if (sessao, ch) in CONTADOS or (not sessao and any(r["chave"] == ch for r in HIST)):
            return
        r = dict(sessao=sessao, chave=ch, paginas=paginas or 0, tokens=tokens)
        CONTADOS.add((sessao, ch)); HIST.append(r)
        try:
            with open(HISTORICO, "a", encoding="utf-8") as f:
                f.write("\n" + json.dumps(dict(r, quando=time.strftime("%Y-%m-%d %H:%M:%S")), ensure_ascii=False))
        except OSError as x:
            print("historico nao gravado:", x, file=sys.stderr)


def conta_antigos():
    """Poe no historico o que foi convertido antes do contador, quando o original ainda existe."""
    try:
        for saida in sorted(A.docling.glob("* - MD")):
            orig = saida.with_name(saida.name[:-5])
            if orig.is_dir():
                for md in saida.rglob("*.md"):
                    A_CONTAR.put((orig / md.relative_to(saida).with_suffix(""), md))
    except OSError as x:
        print("historico antigo:", x, file=sys.stderr)
    w = None
    while True:
        try:
            pdf, md = A_CONTAR.get(timeout=5)
        except queue.Empty:
            if w:
                w.stdin.close(); w.wait(); w = None
            continue
        try:
            ch = chave(pdf.name, pdf.stat().st_size)
            with TRAVA:
                ja = any(r["chave"] == ch for r in HIST)
            if ja or pdf.suffix.lower() not in TIPOS:
                continue
            m = dict(paginas=None, escaneado=False)
            if pdf.suffix.lower() == ".pdf":
                if w is None or w.poll() is not None:
                    w = subprocess.Popen([str(PY), AQUI, "--docling", str(A.docling), "--worker"], env=ENV, text=True, encoding="utf-8",
                                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
                w.stdin.write(json.dumps(dict(contar=str(pdf))) + "\n"); w.stdin.flush()
                m = json.loads(w.stdout.readline())
            if "erro" not in m:
                registra(0, ch, m["paginas"], poupados(m["paginas"], m["escaneado"], len(md.read_text(encoding="utf-8", errors="replace"))))
        except (OSError, ValueError) as x:
            print("nao contei:", pdf, x, file=sys.stderr)
        finally:
            A_CONTAR.task_done()


def resumo_tokens():
    with TRAVA:
        return dict(sessao=sum(r["tokens"] for r in HIST if r["sessao"] == SESSAO), total=sum({r["chave"]: r["tokens"] for r in HIST}.values()),
                    arquivos=len(HIST), contando=A_CONTAR.unfinished_tasks > 0)


def por_sessao():
    s = {}
    with TRAVA:
        for r in HIST:
            x = s.setdefault(r["sessao"], dict(sessao=r["sessao"], atual=r["sessao"] == SESSAO, arquivos=0, paginas=0, tokens=0, nomes=[]))
            x["arquivos"] += 1; x["paginas"] += r["paginas"]; x["tokens"] += r["tokens"]
            x["nomes"] = [r["chave"].rsplit("|", 1)[0], *x["nomes"]][:3]  # os mais recentes
    return sorted(s.values(), key=lambda x: -x["sessao"])


# ---------------------------------------------------------------- cotacao do dolar
# Serie 1 do Banco Central: dolar comercial, venda (PTAX). So consulta; nada do usuario e enviado.
URL_COTACAO = "https://api.bcb.gov.br/dados/serie/bcdata.sgs.1/dados/ultimos/1?formato=json"
DOLAR = dict(valor=None, data=None, manual=None)  # manual: valor digitado, que vence o automatico


def cotacao_ok(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool) and 0 < v < 1000


def le_cotacao():
    try:
        j = json.loads(COTACAO.read_text(encoding="utf-8"))
        DOLAR.update(manual=j["manual"] if cotacao_ok(j.get("manual")) else None)
        if cotacao_ok(j.get("valor")):
            DOLAR.update(valor=j["valor"], data=str(j.get("data") or "")[:10])
    except (OSError, ValueError, AttributeError):
        pass


def muda_cotacao(**k):
    with TRAVA:
        DOLAR.update(k)
        try:
            novo = COTACAO.with_suffix(".parcial")
            novo.write_text(json.dumps(DOLAR), encoding="utf-8"); novo.replace(COTACAO)
        except OSError as x:
            print("cotacao nao gravada:", x, file=sys.stderr)


def busca_cotacao():
    """Tenta ate ter a de hoje, que o Banco Central publica no comeco da tarde. Sem internet, fica a ultima."""
    while True:
        espera = 1800
        if DOLAR["data"] != time.strftime("%d/%m/%Y"):
            try:
                with urllib.request.urlopen(URL_COTACAO, timeout=15) as r:
                    j = json.loads(r.read(10000))[-1]
                v = float(j["valor"])
                if cotacao_ok(v) and (v, j["data"]) != (DOLAR["valor"], DOLAR["data"]):
                    muda_cotacao(valor=v, data=str(j["data"])[:10])
            except Exception as x:
                print("cotacao:", x, file=sys.stderr); espera = 120
        time.sleep(espera)


def inicia_worker():
    global proc
    if proc is None or proc.poll() is not None:
        reg = open(TMP / "interface.log", "wb")
        proc = subprocess.Popen([str(PY), AQUI, "--docling", str(A.docling), "--worker"], env=ENV, text=True,
                                encoding="utf-8", stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=reg)
        reg.close()
    return proc


def para_worker():
    global proc
    if proc and proc.poll() is None:
        proc.kill(); proc.wait()
    proc = None


def livre(p):
    c, i = p, 2
    while c.exists():
        c = p.with_name(f"{p.stem} ({i}){p.suffix}"); i += 1
    return c


def limpa_nome(n):
    return re.sub(r'[\x00-\x1f/\\:*?"<>|]', "_", n).lstrip(". ").encode()[:180].decode(errors="ignore")


def nova(pdf, destino, ocr, fixo=False, temp=False, nome=None):
    with CHEGOU:
        FILA.append(dict(id=uuid.uuid4().hex, nome=nome or pdf.name, pdf=str(pdf),
                         destino=str(destino), fixo=fixo, temp=temp, ocr_pedido=ocr, estado="fila", paginas=None,
                         ocr=None, inicio=None, segundos=None, erro=None, parcial=False, md=None, poupa=None))
        CHEGOU.notify_all()


def processa(t):
    tmp = TMP / f"{t['id']}.md"
    try:
        with TRAVA:
            if t["estado"] != "convertendo":
                return
            w = inicia_worker()
        w.stdin.write(json.dumps(dict(pdf=t["pdf"], md=str(tmp), ocr=t["ocr_pedido"])) + "\n"); w.stdin.flush()
        while True:
            l = w.stdout.readline()
            if not l:
                raise RuntimeError("interrompido")
            m = json.loads(l)
            if "paginas" in m:
                t["paginas"], t["ocr"], esc = m["paginas"], m["ocr"], m.get("escaneado", False); continue
            break
        with TRAVA:
            if t["estado"] != "convertendo":
                return
            if "erro" in m:
                t["erro"], t["estado"] = m["erro"], "erro"; return
            dst = Path(t["destino"])
            try:
                dst.parent.mkdir(parents=True, exist_ok=True)
                if not os.access(dst.parent, os.W_OK):
                    raise PermissionError
            except OSError:
                dst = SAIDA / dst.name; SAIDA.mkdir(exist_ok=True)
            if not t["fixo"]:
                dst = livre(dst)
            parcial = dst.with_name(dst.name + ".parcial")
            shutil.copyfile(tmp, parcial); parcial.replace(dst)
            t["poupa"] = poupados(t["paginas"], esc, len(tmp.read_text(encoding="utf-8")))
            registra(SESSAO, chave(t["nome"], Path(t["pdf"]).stat().st_size), t["paginas"], t["poupa"])
            t.update(md=str(dst), parcial=m["parcial"], estado="pronto")
            if t["temp"]:
                Path(t["pdf"]).unlink(missing_ok=True)
    except Exception as x:
        print("erro:", x, file=sys.stderr)
        with TRAVA:
            if t["estado"] == "convertendo":
                t["estado"], t["erro"] = "erro", "falha"
    finally:
        tmp.unlink(missing_ok=True)
        t["segundos"] = round(time.time() - t["inicio"])


def roda_fila():
    while True:
        with CHEGOU:
            t = next((x for x in FILA if x["estado"] == "fila"), None)
            if not t:
                if not CHEGOU.wait(600):
                    para_worker()  # 10 min parado: libera memoria
                continue
            t["estado"], t["inicio"] = "convertendo", time.time()
        processa(t)


def adiciona_caminho(texto, ocr):
    s = texto.strip().strip("'\"").strip()
    if s.startswith("file://"):
        s = unquote(urlparse(s).path)
    p = Path(s).expanduser()
    if not s or not p.is_absolute():
        return dict(erro="caminho_invalido")
    try:
        if p.is_file():
            if p.suffix.lower() not in TIPOS:
                return dict(erro="tipo")
            nova(p, p.with_suffix(".md"), ocr); return dict(novos=1)
        if not p.is_dir():
            return dict(erro="nao_achei")
    except OSError:
        return dict(erro="nao_achei")
    # pasta: mesma saida do lote_pdf2md.py, entao um continua o trabalho do outro
    p = p.resolve(); saida = p.with_name(p.name + " - MD"); novos = ja = 0; achados = []
    for raiz, dirs, nomes in os.walk(p):
        dirs[:] = sorted(d for d in dirs if not d.startswith("."))
        achados += [Path(raiz) / n for n in sorted(nomes) if n.lower().endswith(TIPOS) and not n.startswith((".", "~$"))]
    with TRAVA:
        naf = {x["pdf"] for x in FILA if x["estado"] in ("fila", "convertendo")}
        for f in achados:
            d = saida / f.relative_to(p).parent / (f.name + ".md")
            if d.exists() or str(f) in naf:
                ja += 1
                if d.exists():
                    A_CONTAR.put((f, d))
            else:
                nova(f, d, ocr, fixo=True); novos += 1
    return dict(novos=novos, ja=ja) if achados else dict(erro="sem_arq")


# janela do sistema para escolher uma pasta (o navegador nao revela caminhos)
SELETOR = (["zenity", "--file-selection", "--directory", "--title=Escolha a pasta"] if shutil.which("zenity")
           else ["kdialog", "--getexistingdirectory", str(Path.home())] if shutil.which("kdialog") else None)


# ---------------------------------------------------------------- servidor
class H(BaseHTTPRequestHandler):
    def log_message(self, *_): pass

    def manda(self, corpo, tipo="application/json", cod=200):
        b = corpo if isinstance(corpo, bytes) else corpo.encode() if isinstance(corpo, str) else json.dumps(corpo).encode()
        self.send_response(cod)
        self.send_header("Content-Type", tipo + ("" if isinstance(corpo, bytes) else "; charset=utf-8"))
        self.send_header("Content-Length", str(len(b)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Frame-Options", "DENY")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers(); self.wfile.write(b)

    def permitido(self, token=True):
        # so aceita a propria pagina, aberta neste computador
        porta = self.server.server_port
        ok = self.headers.get("Host") in (f"127.0.0.1:{porta}", f"localhost:{porta}")
        ok = ok and (not token or hmac.compare_digest(self.headers.get("X-Token", ""), TOKEN))
        if not ok:
            self.close_connection = True; self.manda(dict(erro="negado"), cod=403)
        return ok

    def do_GET(self):
        u = urlparse(self.path)
        if u.path == "/ping":
            return self.manda("pdf-para-md", "text/plain")
        if u.path == "/versao":
            return self.manda(VERSAO, "text/plain")
        if u.path.startswith("/fonte/") and u.path[7:] in FONTES:
            return self.permitido(False) and self.manda(base64.b64decode(FONTES[u.path[7:]]), "font/woff2")
        if u.path == "/":
            return self.permitido(False) and self.manda(PAGINA.replace("__TOKEN__", TOKEN).replace("__SELETOR__", "1" if SELETOR else ""), "text/html")
        if not self.permitido():
            return
        if u.path == "/api/estado":
            with TRAVA:
                return self.manda(dict(tokens=resumo_tokens(), dolar=DOLAR, itens=[dict({k: t[k] for k in ("id", "nome", "estado", "paginas", "ocr", "segundos", "erro",
                                   "parcial", "md", "poupa")}, decorrido=round(time.time() - t["inicio"]) if t["inicio"] else 0)
                                   for t in FILA]))
        if u.path == "/api/historico":
            return self.manda(por_sessao())
        if u.path == "/api/md":
            t = self.acha(parse_qs(u.query).get("id", [""])[0])
            try:
                return self.manda(Path(t["md"]).read_text(encoding="utf-8"), "text/plain")
            except (TypeError, OSError):
                pass
        self.manda(dict(erro="nao_achei"), cod=404)

    def acha(self, i):
        with TRAVA:
            return next((t for t in FILA if t["id"] == i), None)

    def do_POST(self):
        if not self.permitido():
            return
        u = urlparse(self.path); q = parse_qs(u.query); tam = int(self.headers.get("Content-Length") or 0)
        if u.path == "/api/upload":
            nome = q.get("nome", [""])[0]
            pasta = [x for x in map(limpa_nome, q.get("pasta", [""])[0].split("/")) if x]  # veio de uma pasta arrastada
            ext = Path(nome).suffix.lower()
            if ext not in TIPOS:
                self.close_connection = True; return self.manda(dict(erro="tipo"), cod=400)
            nome = limpa_nome(nome[:-len(ext)]) or "arquivo"
            alvo = ENTRADA / (uuid.uuid4().hex + ext); falta = tam
            with open(alvo, "wb") as f:
                while falta and (b := self.rfile.read(min(falta, 1 << 20))):
                    f.write(b); falta -= len(b)
            if falta or not tam:
                alvo.unlink(); return self.manda(dict(erro="envio"), cod=400)
            modo = self.modo(q.get("ocr", ["auto"])[0])
            if not pasta:
                nova(alvo, SAIDA / (nome + ".md"), modo, temp=True, nome=nome + ext)
                return self.manda(dict(novos=1))
            dst = SAIDA.joinpath(*pasta) / (nome + ext + ".md")
            with TRAVA:
                if dst.exists() or any(t["destino"] == str(dst) and t["estado"] in ("fila", "convertendo") for t in FILA):
                    alvo.unlink(); return self.manda(dict(novos=0, ja=1))
                nova(alvo, dst, modo, fixo=True, temp=True, nome="/".join(pasta) + "/" + nome + ext)
            return self.manda(dict(novos=1))
        try:
            j = json.loads(self.rfile.read(tam) or b"{}")
        except ValueError:
            return self.manda(dict(erro="pedido"), cod=400)
        if u.path == "/api/caminho":
            return self.manda(adiciona_caminho(str(j.get("caminho", "")), self.modo(j.get("ocr"))))
        if u.path == "/api/cotacao":  # null volta para a automatica
            v = j.get("valor")
            if v is not None and not cotacao_ok(v):
                return self.manda(dict(erro="cotacao"), cod=400)
            muda_cotacao(manual=v)
            return self.manda(DOLAR)
        if u.path == "/api/encerrar":
            self.manda(dict(ok=True))
            with TRAVA:
                for t in FILA: t["estado"] = "cancelado" if t["estado"] in ("fila", "convertendo") else t["estado"]
                para_worker()
            return threading.Thread(target=self.server.shutdown).start()
        if u.path == "/api/escolher":
            try:
                e = subprocess.run(SELETOR, capture_output=True, text=True)
                return self.manda(dict(caminho=e.stdout.strip()))
            except (OSError, TypeError):
                return self.manda(dict(erro="abrir"))
        if u.path == "/api/parar":  # tira da fila o que ainda nao comecou
            with TRAVA:
                for t in FILA:
                    if t["estado"] == "fila": t["estado"] = "cancelado"
            return self.manda(dict(ok=True))
        if u.path == "/api/limpar":
            with TRAVA:
                for t in [t for t in FILA if t["estado"] not in ("fila", "convertendo")]:
                    if t["temp"]: Path(t["pdf"]).unlink(missing_ok=True)
                    FILA.remove(t)
            return self.manda(dict(ok=True))
        t = self.acha(j.get("id"))
        if not t:
            return self.manda(dict(erro="nao_achei"), cod=404)
        if u.path == "/api/cancelar":
            with TRAVA:
                rodando = t["estado"] == "convertendo"
                if rodando or t["estado"] == "fila":
                    t["estado"] = "cancelado"
                if rodando:
                    para_worker()
        elif u.path == "/api/tentar":
            with CHEGOU:
                if t["estado"] in ("erro", "cancelado"):
                    t.update(estado="fila", erro=None, inicio=None, segundos=None, paginas=None, ocr=None)
                    CHEGOU.notify_all()
        elif u.path == "/api/abrir" and t["md"]:
            try:
                subprocess.Popen(["xdg-open", str(Path(t["md"]).parent)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            except OSError:
                return self.manda(dict(erro="abrir"))
        self.manda(dict(ok=True))

    @staticmethod
    def modo(m): return m if m in ("auto", "sim", "nao") else "auto"


PAGINA = r"""@@PAGINA@@"""
FONTES = {  # licenca SIL OFL 1.1
@@FONTES@@}


def troca_versao(url):
    """Fechar a janela nao encerra o programa: se o que esta aberto e de outra versao, encerra para abrir esta.
    Devolve False se for a mesma versao ou se houver conversao em andamento."""
    def pede(c, token=None, dados=None):
        r = urllib.request.Request(url + c, data=dados, headers={"X-Token": token} if token else {})
        return urllib.request.urlopen(r, timeout=5).read().decode()
    try:
        if pede("versao") == VERSAO:
            return False
    except OSError:
        pass  # versoes antigas nao tem /versao
    try:
        token = re.search(r'TK="([\w-]+)"', pede("")).group(1)
        e = json.loads(pede("api/estado", token))
        if any(t["estado"] in ("fila", "convertendo") for t in (e["itens"] if isinstance(e, dict) else e)):
            msg = "A versão antiga ainda está convertendo. Quando terminar, clique em Encerrar e abra de novo para usar a nova."
            print(msg)
            if shutil.which("notify-send"):
                subprocess.run(["notify-send", "Polpa", msg])
            return False
        pede("api/encerrar", token, b"{}")
        for _ in range(50):
            time.sleep(0.2)
            pede("ping")
    except OSError:
        return True  # parou de responder: encerrou
    except (AttributeError, ValueError, KeyError, TypeError):
        pass
    return False


def main():
    url = f"http://127.0.0.1:{A.porta}/"
    try:
        if urllib.request.urlopen(url + "ping", timeout=1).read() == b"pdf-para-md":
            if not troca_versao(url):
                print("Ja estava aberto:", url)
                return A.nao_abrir or abre_janela(url)
    except OSError:
        pass
    for d in (TMP, ENTRADA, SAIDA):
        d.mkdir(parents=True, exist_ok=True)
    for f in ENTRADA.glob("*.*"):  # copias temporarias de uma sessao anterior
        f.unlink()
    ThreadingHTTPServer.daemon_threads = True
    for porta in range(A.porta, A.porta + 10):
        try:
            s = ThreadingHTTPServer(("127.0.0.1", porta), H); break
        except OSError:
            continue
    else:
        sys.exit("ERRO: nenhuma porta livre")
    url = f"http://127.0.0.1:{porta}/"
    le_historico(); le_cotacao()
    threading.Thread(target=busca_cotacao, daemon=True).start()
    threading.Thread(target=roda_fila, daemon=True).start()
    threading.Thread(target=conta_antigos, daemon=True).start()
    print(f"Polpa aberto em {url}\nPara encerrar: botao Encerrar na pagina, ou Ctrl+C aqui.")
    if not A.nao_abrir:
        abre_janela(url)
    try:
        s.serve_forever()
    except KeyboardInterrupt:
        print()
    finally:
        para_worker()


main()
