//! Polpa: a janela, a fila e os pedidos da tela. Nenhum documento sai deste computador.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod contas;
mod motor;
mod nvidia;
use contas::{Dolar, Historico};
use nvidia::{Fase, Nvidia};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{Arc, Condvar, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tauri::{AppHandle, DragDropEvent, Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent, http::{Request, Response}};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

const TIPOS: [&str; 3] = ["pdf", "docx", "epub"];

#[derive(Clone, Copy, PartialEq)]
enum Estado { Fila, Convertendo, Pronto, Erro, Cancelado }
use Estado::*;

struct Item {
    id: u64, nome: String, origem: PathBuf, destino: PathBuf, fixo: bool, pedido: String, estado: Estado,
    paginas: Option<u64>, feitas: u64, ocr: Option<bool>, inicio: Option<Instant>, segundos: Option<u64>,
    erro: Option<String>, parcial: bool, md: Option<PathBuf>, poupa: u64,
    placa: bool, placa_falhou: bool, usos: (u64, u64), uso: Option<u32>, // soma e quantidade de medidas; a ultima
}

impl Item {
    fn json(&self) -> Value {
        let estado = match self.estado { Fila => "fila", Convertendo => "convertendo", Pronto => "pronto", Erro => "erro", Cancelado => "cancelado" };
        json!({"id": self.id, "nome": self.nome, "estado": estado, "paginas": self.paginas, "feitas": self.feitas, "ocr": self.ocr, "segundos": self.segundos,
            "decorrido": self.inicio.map_or(0, |t| t.elapsed().as_secs()), "erro": self.erro, "parcial": self.parcial, "md": self.md, "poupa": self.poupa, "placa": self.placa, "placa_falhou": self.placa_falhou,
            "uso": self.uso, "uso_medio": self.usos.0.checked_div(self.usos.1)})
    }
}

struct Dados { fila: Vec<Item>, ultimo: u64, hist: Historico, dolar: Dolar, filho: Option<Child> }

type Canal = (ChildStdin, BufReader<ChildStdout>);

struct Polpa { d: Mutex<Dados>, chegou: Condvar, recursos: PathBuf, pasta: PathBuf, saida: PathBuf, nv: Nvidia }

impl Polpa {
    fn dados(&self) -> MutexGuard<'_, Dados> { self.d.lock().unwrap() }

    fn worker(&self, placa: bool, log: &str) -> std::io::Result<Child> {
        use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
        let mut c = Command::new(std::env::current_exe()?);
        c.arg("--worker").current_dir(&self.recursos) // o docling.rs procura os modelos em .models, na pasta atual
            .env("ORT_DYLIB_PATH", self.recursos.join(format!(".models/onnxruntime/{DLL_PREFIX}onnxruntime{DLL_SUFFIX}")))
            .env("DOCLING_RS_EP", "cpu") // sem isto, o docling.rs procura os modelos de placa de video
            .stdin(Stdio::piped()).stdout(Stdio::piped())
            .stderr(std::fs::File::create(self.pasta.join(log)).map_or(Stdio::null(), Stdio::from));
        if placa { c.envs(self.nv.ambiente()); }
        c.spawn()
    }

    fn inicia_worker(&self, id: u64, placa: bool) -> Option<Canal> {
        let mut d = self.dados();
        if !d.fila.iter().any(|t| t.id == id && t.estado == Convertendo) { return None; } // cancelado antes de comecar
        let mut f = self.worker(placa, if placa { "polpa-nvidia.log" } else { "polpa.log" }).map_err(|e| eprintln!("worker: {e}")).ok()?;
        let canal = (f.stdin.take()?, BufReader::new(f.stdout.take()?));
        d.filho = Some(f);
        Some(canal)
    }

    fn roda_fila(&self) {
        let mut canal = None;
        let mut na_placa = false;
        loop {
            let mut d = self.dados();
            let Some(t) = d.fila.iter_mut().find(|t| t.estado == Fila) else {
                let (mut d, espera) = self.chegou.wait_timeout(d, Duration::from_secs(600)).unwrap();
                if espera.timed_out() { para_worker(&mut d); canal = None; } // 10 min parado: libera memoria
                continue;
            };
            (t.estado, t.inicio) = (Convertendo, Some(Instant::now()));
            let (id, pedido) = (t.id, json!({"arq": t.origem, "ocr": t.pedido}));
            drop(d);
            let ligada = self.nv.fase() == Fase::Ligado;
            let mut placa = ligada;
            let r = loop {
                if let Some(t) = self.dados().acha(id) {
                    let pdf = t.origem.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")); // so PDF usa a placa
                    (t.placa, t.placa_falhou, t.usos, t.uso) = (placa && pdf, ligada && !placa && pdf, (0, 0), None);
                }
                if placa != na_placa { canal = None; para_worker(&mut self.dados()); na_placa = placa; }
                if canal.is_none() { canal = self.inicia_worker(id, placa); }
                let r = canal.as_mut().and_then(|c| self.conversa(c, id, &pedido));
                if r.is_none() { canal = None; para_worker(&mut self.dados()); }
                // a placa pode falhar onde o processador nao falha; sem memoria para um modelo, a conversao vem "parcial"
                if placa && r.as_ref().is_none_or(|r| r["erro"] == "falha" || r["parcial"] == true) { placa = false; continue; }
                break r;
            };
            self.termina(id, r.unwrap_or(json!({"erro": "falha"})));
        }
    }

    /// Manda o pedido e devolve a resposta final; None se o processo morreu ou foi cancelado.
    fn conversa(&self, (entra, sai): &mut Canal, id: u64, pedido: &Value) -> Option<Value> {
        writeln!(entra, "{pedido}").and_then(|_| entra.flush()).ok()?;
        for l in sai.lines() {
            let Ok(v) = serde_json::from_str::<Value>(&l.ok()?) else { continue };
            let Some(feitas) = v["feitas"].as_u64() else { return Some(v) };
            if let Some(t) = self.dados().acha(id) { (t.feitas, t.paginas) = (feitas, v["paginas"].as_u64()); }
        }
        None
    }

    fn termina(&self, id: u64, r: Value) {
        let mut d = self.dados();
        let Some(t) = d.acha(id) else { return };
        t.segundos = t.inicio.map(|i| i.elapsed().as_secs());
        if t.estado != Convertendo { return; }
        let gravado = match r["md"].as_str() {
            Some(md) => self.grava(t, md).map(|p| (p, md.chars().count())).map_err(|e| { eprintln!("nao gravei: {e}"); "gravar".to_string() }),
            None => Err(r["erro"].as_str().unwrap_or("falha").into()),
        };
        match gravado {
            Err(e) => (t.estado, t.erro) = (Erro, Some(e)),
            Ok((p, letras)) => {
                let paginas = t.paginas.unwrap_or(0);
                t.poupa = contas::poupados(paginas, r["escaneado"] == true, letras);
                (t.estado, t.md, t.ocr, t.parcial) = (Pronto, Some(p), r["ocr"].as_bool(), r["parcial"] == true);
                let nome = t.origem.file_name().unwrap_or_default().to_string_lossy();
                let ch = contas::chave(&nome, t.origem.metadata().map_or(0, |m| m.len()));
                let poupa = t.poupa;
                d.hist.registra(ch, paginas, poupa);
            }
        }
    }

    /// Grava ao lado do original; se la nao der (CD, pasta de outra pessoa), na pasta Polpa.
    fn grava(&self, t: &Item, md: &str) -> std::io::Result<PathBuf> {
        let em = |alvo: PathBuf| {
            std::fs::create_dir_all(alvo.parent().unwrap())?;
            let mut parcial = alvo.clone().into_os_string();
            parcial.push(".parcial");
            std::fs::write(&parcial, md).and_then(|_| std::fs::rename(&parcial, &alvo)).inspect_err(|_| { let _ = std::fs::remove_file(&parcial); })?;
            Ok(alvo)
        };
        em(if t.fixo { t.destino.clone() } else { livre(&t.destino) }).or_else(|_: std::io::Error| em(livre(&self.saida.join(t.destino.file_name().unwrap()))))
    }

    fn adiciona(&self, texto: &str, pedido: &str) -> Value {
        let s = texto.trim().trim_matches(['\'', '"']).trim();
        let s = match s.strip_prefix("file://") { Some(u) => percent_encoding::percent_decode_str(u).decode_utf8_lossy().into_owned(), None => s.into() };
        let p = match s.strip_prefix("~/") { Some(r) => self.saida.with_file_name(r), None => PathBuf::from(&s) };
        if !p.is_absolute() { return json!({"erro": "caminho_invalido"}); }
        let mut d = self.dados();
        if p.is_file() {
            if !serve(&p) { return json!({"erro": "tipo"}); }
            d.poe(p.clone(), p.with_extension("md"), false, pedido);
            self.chegou.notify_all();
            return json!({"novos": 1});
        }
        let (true, Some(nome)) = (p.is_dir(), p.file_name()) else { return json!({"erro": "nao_achei"}) };
        let mut saida = nome.to_owned();
        saida.push(" - MD");
        let saida = p.with_file_name(saida);
        let mut achados = vec![];
        varre(&p, &mut achados);
        if achados.is_empty() { return json!({"erro": "sem_arq"}); }
        let (mut novos, mut ja) = (0, 0);
        for f in achados {
            let mut alvo = saida.join(f.strip_prefix(&p).unwrap()).into_os_string();
            alvo.push(".md");
            if Path::new(&alvo).exists() || d.fila.iter().any(|t| t.origem == f && matches!(t.estado, Fila | Convertendo)) { ja += 1; continue; }
            d.poe(f, alvo.into(), true, pedido);
            novos += 1;
        }
        self.chegou.notify_all();
        json!({"novos": novos, "ja": ja})
    }

    /// Baixa o complemento e converte uma pagina de teste na placa. So liga se ela responder.
    fn instala_nvidia(&self) {
        let r = self.nv.baixa().map_err(|e| { eprintln!("complemento: {e}"); if e.kind() == std::io::ErrorKind::StorageFull { "espaco" } else { "baixar" } });
        if self.nv.fase() != Fase::Baixando { return self.nv.remove(); } // cancelado
        if let Err(e) = r { return self.nv.muda(Fase::Erro(e)); }
        self.nv.muda(Fase::Testando);
        let teste = self.pasta.join("teste-nvidia.pdf");
        let ok = std::fs::write(&teste, include_bytes!("../teste.pdf")).and_then(|_| self.worker(true, "polpa-nvidia.log")).and_then(|mut f| {
            writeln!(f.stdin.take().unwrap(), "{}", json!({"arq": teste, "ocr": "sim"}))?; // com OCR, para passar por todos os modelos
            let ok = BufReader::new(f.stdout.take().unwrap()).lines().map_while(Result::ok).any(|l| l.contains("\"md\""));
            f.wait().map(|_| ok)
        }).and_then(|ok| if ok { self.nv.liga() } else { Err(std::io::Error::other("a placa nao converteu")) });
        let _ = std::fs::remove_file(teste);
        if let Err(e) = ok { eprintln!("complemento: {e}"); self.nv.muda(Fase::Erro("placa")); }
    }

    fn busca_cotacao(&self) {
        // tenta ate ter a de hoje, que o Banco Central publica no comeco da tarde; sem internet, fica a ultima
        loop {
            let mut espera = 1800;
            if self.dados().dolar.data != Some(contas::hoje()) {
                match contas::consulta_cotacao() {
                    Some((v, data)) => { let mut d = self.dados(); (d.dolar.valor, d.dolar.data) = (Some(v), Some(data)); d.dolar.grava(); }
                    None => espera = 120,
                }
            }
            std::thread::sleep(Duration::from_secs(espera));
        }
    }

    /// A tela pergunta uma vez por segundo; cada pergunta e uma medida do uso da placa.
    fn mede(&self, d: &mut Dados) {
        let Some(t) = d.fila.iter_mut().find(|t| t.estado == Convertendo && t.placa) else { return self.nv.larga_medidor() };
        t.uso = self.nv.uso();
        if let Some(u) = t.uso { t.usos = (t.usos.0 + u as u64, t.usos.1 + 1); }
    }

    fn ajuda(&self, s: &str) -> Vec<u8> {
        let pasta = self.pasta.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;");
        s.replace("__VERSAO__", env!("CARGO_PKG_VERSION")).replace("__DADOS__", &pasta).into_bytes()
    }

    fn atende(&self, app: &AppHandle, r: &Request<Vec<u8>>) -> Response<Vec<u8>> {
        let ok = |tipo: &str, b: Vec<u8>| Response::builder().header("Content-Type", tipo).header("Cache-Control", "no-store")
            .header("Content-Security-Policy", "default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:").body(b).unwrap();
        let j: Value = serde_json::from_slice(r.body()).unwrap_or_default();
        let c = r.uri().path();
        ok("application/json", match c {
            "/" => return ok("text/html; charset=utf-8", include_bytes!("../pagina.html").to_vec()),
            "/fonte/familjen.woff2" => return ok("font/woff2", include_bytes!("../../fonte/fontes/familjen.woff2").to_vec()),
            "/fonte/literata.woff2" => return ok("font/woff2", include_bytes!("../../fonte/fontes/literata.woff2").to_vec()),
            "/fonte/literata-italico.woff2" => return ok("font/woff2", include_bytes!("../../fonte/fontes/literata-italico.woff2").to_vec()),
            "/ajuda/pt" => return ok("text/html; charset=utf-8", self.ajuda(include_str!("../ajuda/pt.html"))),
            "/ajuda/en" => return ok("text/html; charset=utf-8", self.ajuda(include_str!("../ajuda/en.html"))),
            "/licencas" => return ok("text/plain; charset=utf-8", include_bytes!("../licencas.txt").to_vec()),
            "/api/site" => match j["url"].as_str() { Some(u) if u.starts_with("https://") && abre(u.as_ref()).is_ok() => json!({"ok": true}), _ => json!({"erro": "abrir"}) },
            "/api/estado" => { let mut d = self.dados(); self.mede(&mut d); json!({"tokens": d.hist.resumo(), "dolar": d.dolar.json(), "nvidia": self.nv.json(), "itens": d.fila.iter().map(Item::json).collect::<Value>()}) }
            "/api/historico" => self.dados().hist.por_sessao(),
            "/api/caminho" => self.varios(&j),
            "/api/escolher" => {
                let janela = app.dialog().file();
                let l = if j["pasta"] == true { janela.blocking_pick_folder().map(|p| vec![p]) } else { janela.add_filter("PDF, DOCX, EPUB", &TIPOS).blocking_pick_files() };
                l.unwrap_or_default().into_iter().filter_map(|p| p.into_path().ok()).map(|p| json!(p)).collect()
            }
            "/api/cotacao" => { // null volta para a automatica
                let v = j["valor"].as_f64();
                if !j["valor"].is_null() && !v.as_ref().is_some_and(contas::cotacao_ok) { json!({"erro": "cotacao"}) } else { let mut d = self.dados(); d.dolar.manual = v; d.dolar.grava(); d.dolar.json() }
            }
            "/api/encerrar" => {
                // a pergunta e do sistema: o confirm() da pagina nao aparece no WebKitGTK
                let t = |k: &str| j[k].as_str().unwrap_or("OK").to_string();
                let vivo = self.dados().vivo();
                if !vivo || app.dialog().message(t("pergunta")).title("Polpa").kind(MessageDialogKind::Warning).buttons(MessageDialogButtons::OkCancelCustom(t("sim"), t("nao"))).blocking_show() { app.exit(0); }
                json!({"ok": true})
            }
            "/api/nvidia" => {
                if j["liga"] == true {
                    let p = app.state::<Arc<Polpa>>().inner().clone();
                    if self.nv.comeca() { std::thread::spawn(move || p.instala_nvidia()); }
                } else if self.nv.fase() == Fase::Baixando { self.nv.muda(Fase::Cancelando); } // quem baixa ve e apaga
                else if !matches!(self.nv.fase(), Fase::Testando | Fase::Cancelando) {
                    let mut d = self.dados();
                    if !d.vivo() { para_worker(&mut d); } // solta as bibliotecas
                    drop(d);
                    self.nv.remove();
                }
                json!({"ok": true})
            }
            "/api/parar" => { self.dados().fila.iter_mut().filter(|t| t.estado == Fila).for_each(|t| t.estado = Cancelado); json!({"ok": true}) }
            "/api/limpar" => { self.dados().fila.retain(|t| matches!(t.estado, Fila | Convertendo)); json!({"ok": true}) }
            _ => {
                let mut d = self.dados();
                let Some(t) = d.acha(j["id"].as_u64().unwrap_or(0)) else { return ok("application/json", br#"{"erro":"nao_achei"}"#.to_vec()) };
                match c {
                    "/api/cancelar" if t.estado == Fila => t.estado = Cancelado,
                    "/api/cancelar" if t.estado == Convertendo => { t.estado = Cancelado; para_worker(&mut d); }
                    "/api/tentar" if matches!(t.estado, Erro | Cancelado) => {
                        (t.estado, t.erro, t.inicio, t.segundos, t.paginas, t.feitas, t.ocr) = (Fila, None, None, None, None, 0, None);
                        self.chegou.notify_all();
                    }
                    "/api/abrir" => if t.md.as_deref().and_then(Path::parent).is_some_and(|p| abre(p).is_err()) { return ok("application/json", br#"{"erro":"abrir"}"#.to_vec()); },
                    "/api/md" => match t.md.as_ref().and_then(|m| std::fs::read_to_string(m).ok()) {
                        Some(md) => return ok("application/json", json!({"md": md}).to_string().into_bytes()),
                        None => return ok("application/json", br#"{"erro":"sumiu"}"#.to_vec()),
                    },
                    _ => {}
                }
                json!({"ok": true})
            }
        }.to_string().into_bytes())
    }

    /// Um ou varios caminhos: soma os resultados e guarda o ultimo erro. `ja` so aparece quando havia pasta.
    fn varios(&self, j: &Value) -> Value {
        let pedido = j["ocr"].as_str().filter(|m| ["sim", "nao"].contains(m)).unwrap_or("auto");
        let mut r = json!({"novos": 0});
        for c in j["caminhos"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            let x = self.adiciona(c, pedido);
            if let Some(e) = x.get("erro") { r["erro"] = e.clone(); continue; }
            r["novos"] = json!(r["novos"].as_u64().unwrap_or(0) + x["novos"].as_u64().unwrap_or(0));
            if let Some(n) = x["ja"].as_u64() { r["ja"] = json!(r["ja"].as_u64().unwrap_or(0) + n); }
        }
        r
    }
}

impl Dados {
    fn vivo(&self) -> bool { self.fila.iter().any(|t| matches!(t.estado, Fila | Convertendo)) }
    fn acha(&mut self, id: u64) -> Option<&mut Item> { self.fila.iter_mut().find(|t| t.id == id) }
    fn poe(&mut self, origem: PathBuf, destino: PathBuf, fixo: bool, pedido: &str) {
        self.ultimo += 1;
        let nome = origem.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.fila.push(Item { id: self.ultimo, nome, origem, destino, fixo, pedido: pedido.into(), estado: Fila, paginas: None, feitas: 0, ocr: None,
            inicio: None, segundos: None, erro: None, parcial: false, md: None, poupa: 0,
            placa: false, placa_falhou: false, usos: (0, 0), uso: None });
    }
}

fn para_worker(d: &mut Dados) {
    if let Some(mut f) = d.filho.take() { let _ = f.kill(); let _ = f.wait(); }
}

/// Abre uma pasta ou um endereco no programa padrao do sistema.
fn abre(o: &Path) -> std::io::Result<()> {
    let com = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let mut f = Command::new(com).arg(o).spawn()?;
    std::thread::spawn(move || f.wait());
    Ok(())
}

fn serve(p: &Path) -> bool { p.extension().is_some_and(|e| TIPOS.iter().any(|t| e.eq_ignore_ascii_case(t))) }

/// O primeiro nome que ainda nao existe: livro.md, livro (2).md...
fn livre(p: &Path) -> PathBuf {
    let base = p.file_stem().unwrap().to_string_lossy();
    (1..).map(|i| if i == 1 { p.to_path_buf() } else { p.with_file_name(format!("{base} ({i}).md")) }).find(|c| !c.exists()).unwrap()
}

/// Arquivos que da para converter, em ordem, sem ocultos nem temporarios do Word. Nao segue atalhos de pasta, que podem dar voltas.
fn varre(p: &Path, achados: &mut Vec<PathBuf>) {
    let mut l: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().filter(|e| { let n = e.file_name(); let n = n.to_string_lossy(); !n.starts_with('.') && !n.starts_with("~$") }).collect();
    l.sort_by_key(|e| e.file_name());
    for e in l {
        if e.file_type().is_ok_and(|t| t.is_dir()) { varre(&e.path(), achados) } else if serve(&e.path()) && e.path().is_file() { achados.push(e.path()) }
    }
}

fn main() {
    if std::env::args().nth(1).is_some_and(|a| a == "--worker") { return motor::worker(); }
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); }))
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol("polpa", |c, r, responde| {
            let app = c.app_handle().clone();
            std::thread::spawn(move || responde.respond(app.state::<Arc<Polpa>>().atende(&app, &r)));
        })
        .on_window_event(|w, e| {
            let js = |s: String| { if let Some(v) = w.get_webview_window("main") { let _ = v.eval(s); } };
            match e {
                WindowEvent::DragDrop(DragDropEvent::Enter { .. }) => js("sobre(true)".into()),
                WindowEvent::DragDrop(DragDropEvent::Leave) => js("sobre(false)".into()),
                WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => js(format!("sobre(false);caminhos({})", json!(paths))),
                WindowEvent::CloseRequested { api, .. } if w.state::<Arc<Polpa>>().dados().vivo() => {
                    api.prevent_close();
                    js("$('encerrar').click()".into()); // a tela pergunta antes
                }
                _ => {}
            }
        })
        .setup(|app| {
            let pasta = app.path().data_dir()?.join("polpa");
            std::fs::create_dir_all(&pasta)?;
            let d = Dados { fila: vec![], ultimo: 0, filho: None, hist: Historico::abre(pasta.join("historico_tokens.jsonl")), dolar: Dolar::abre(pasta.join("cotacao.json")) };
            let p = Arc::new(Polpa { d: Mutex::new(d), chegou: Condvar::new(), recursos: app.path().resource_dir()?, saida: app.path().home_dir()?.join("Polpa"), nv: Nvidia::abre(pasta.join("nvidia")), pasta });
            app.manage(p.clone());
            let q = p.clone();
            std::thread::spawn(move || q.roda_fila());
            std::thread::spawn(move || p.busca_cotacao());
            WebviewWindowBuilder::new(app, "main", WebviewUrl::CustomProtocol("polpa://localhost/".parse()?)).title("Polpa").inner_size(1180., 820.).min_inner_size(420., 480.).build()?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("a janela nao abriu");
    app.run(|app, e| if let RunEvent::Exit = e { para_worker(&mut app.state::<Arc<Polpa>>().dados()); });
}
