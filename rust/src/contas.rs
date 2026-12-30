//! Tokens poupados, historico por sessao e cotacao do dolar.
use serde_json::{Value, json};
use std::{collections::{HashMap, HashSet}, io::Write, path::PathBuf, time::Duration};

// Num PDF, o Claude recebe de cada pagina o texto e uma imagem; o .md dispensa a imagem.
//   https://platform.claude.com/docs/en/build-with-claude/pdf-support
// 1.560 e o custo de uma imagem de pagina na resolucao padrao; modelos novos podem gastar mais.
const IMAGEM_PAGINA: f64 = 1560.;
const LETRAS_TOKEN: f64 = 3.5;

pub fn poupados(paginas: u64, escaneado: bool, letras: usize) -> u64 {
    // escaneado: o PDF iria so como imagem, entao o texto do .md e custo novo. DOCX e EPUB: zero paginas, zero tokens
    (paginas as f64 * IMAGEM_PAGINA - if escaneado { letras as f64 / LETRAS_TOKEN } else { 0. }).max(0.).round() as u64
}

/// Identifica o arquivo no historico. Mesma regra do Polpa em Python, para o historico antigo continuar valendo.
pub fn chave(nome: &str, tam: u64) -> String {
    let s: String = nome.chars().map(|c| if c < ' ' || "/\\:*?\"<>|".contains(c) { '_' } else { c }).collect();
    let s = s.trim_start_matches(['.', ' ']);
    format!("{}|{tam}", &s[..s.floor_char_boundary(180)])
}

struct Linha { sessao: i64, chave: String, paginas: u64, tokens: u64 }

pub struct Historico { arq: PathBuf, sessao: i64, linhas: Vec<Linha>, contados: HashSet<(i64, String)> }

impl Historico {
    pub fn abre(arq: PathBuf) -> Self {
        let mut h = Self { sessao: chrono::Local::now().timestamp(), linhas: vec![], contados: HashSet::new(), arq };
        for l in String::from_utf8_lossy(&std::fs::read(&h.arq).unwrap_or_default()).lines() {
            let Ok(v) = serde_json::from_str::<Value>(l) else { continue }; // linha cortada por queda de energia
            let (Some(sessao), Some(chave), Some(tokens)) = (v["sessao"].as_i64(), v["chave"].as_str(), v["tokens"].as_u64()) else { continue };
            h.soma(Linha { sessao, chave: chave.into(), paginas: v["paginas"].as_u64().unwrap_or(0), tokens });
        }
        h
    }

    fn soma(&mut self, l: Linha) -> bool {
        let novo = self.contados.insert((l.sessao, l.chave.clone()));
        if novo { self.linhas.push(l); }
        novo
    }

    /// Um arquivo aparece uma vez em cada sessao, e uma vez so no total.
    pub fn registra(&mut self, chave: String, paginas: u64, tokens: u64) {
        let v = json!({"sessao": self.sessao, "chave": chave, "paginas": paginas, "tokens": tokens, "quando": chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()});
        if !self.soma(Linha { sessao: self.sessao, chave, paginas, tokens }) { return; }
        let r = std::fs::OpenOptions::new().create(true).append(true).open(&self.arq).and_then(|mut f| f.write_all(format!("\n{v}").as_bytes()));
        if let Err(e) = r { eprintln!("historico nao gravado: {e}"); }
    }

    pub fn resumo(&self) -> Value {
        let sessao: u64 = self.linhas.iter().filter(|l| l.sessao == self.sessao).map(|l| l.tokens).sum();
        let total: u64 = self.linhas.iter().map(|l| (&l.chave, l.tokens)).collect::<HashMap<_, _>>().values().sum();
        json!({"sessao": sessao, "total": total, "arquivos": self.linhas.len()})
    }

    pub fn por_sessao(&self) -> Value {
        let mut ids: Vec<i64> = self.linhas.iter().map(|l| l.sessao).collect::<HashSet<_>>().into_iter().collect();
        ids.sort_by_key(|s| -s);
        ids.iter().map(|&s| {
            let ls: Vec<_> = self.linhas.iter().filter(|l| l.sessao == s).collect();
            json!({"sessao": s, "atual": s == self.sessao, "arquivos": ls.len(), "paginas": ls.iter().map(|l| l.paginas).sum::<u64>(), "tokens": ls.iter().map(|l| l.tokens).sum::<u64>(),
                "nomes": ls.iter().rev().take(3).map(|l| l.chave.rsplit_once('|').map_or(&*l.chave, |x| x.0)).collect::<Vec<_>>()})
        }).collect()
    }
}

// Serie 1 do Banco Central: dolar comercial, venda (PTAX). So consulta; nada do usuario e enviado.
const URL_COTACAO: &str = "https://api.bcb.gov.br/dados/serie/bcdata.sgs.1/dados/ultimos/1?formato=json";

/// `manual` e o valor digitado, que vence o automatico.
pub struct Dolar { arq: PathBuf, pub valor: Option<f64>, pub data: Option<String>, pub manual: Option<f64> }

pub fn cotacao_ok(v: &f64) -> bool { *v > 0. && *v < 1000. }

impl Dolar {
    pub fn abre(arq: PathBuf) -> Self {
        let v: Value = std::fs::read(&arq).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let n = |k: &str| v[k].as_f64().filter(cotacao_ok);
        Self { valor: n("valor"), data: n("valor").and(v["data"].as_str()).map(|d| d.chars().take(10).collect()), manual: n("manual"), arq }
    }
    pub fn json(&self) -> Value { json!({"valor": self.valor, "data": self.data, "manual": self.manual}) }
    pub fn grava(&self) {
        let novo = self.arq.with_extension("parcial");
        if let Err(e) = std::fs::write(&novo, self.json().to_string()).and_then(|_| std::fs::rename(&novo, &self.arq)) { eprintln!("cotacao nao gravada: {e}"); }
    }
}

/// Os certificados do sistema, para funcionar tambem em redes de empresa.
pub fn certificados() -> ureq::tls::TlsConfig { ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier).build() }

pub fn hoje() -> String { chrono::Local::now().format("%d/%m/%Y").to_string() }

pub fn consulta_cotacao() -> Option<(f64, String)> {
    let corpo = ureq::get(URL_COTACAO).config().tls_config(certificados()).timeout_global(Some(Duration::from_secs(15))).build().call()
        .and_then(|mut r| r.body_mut().with_config().limit(10_000).read_to_string()).map_err(|e| eprintln!("cotacao: {e}")).ok()?;
    le_cotacao(&corpo)
}

fn le_cotacao(corpo: &str) -> Option<(f64, String)> {
    let v: Value = serde_json::from_str(corpo).ok()?;
    let u = v.as_array()?.last()?;
    Some((u["valor"].as_str()?.parse().ok().filter(cotacao_ok)?, u["data"].as_str()?.chars().take(10).collect()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contas() {
        assert_eq!(poupados(10, false, 99_999), 15_600);
        assert_eq!(poupados(1, true, 3_500), 560);
        assert_eq!(poupados(1, true, 35_000), 0);
        assert_eq!(poupados(0, false, 5_000), 0);
        assert_eq!(chave(".. a:b?.pdf", 7), "a_b_.pdf|7");
        assert_eq!(chave(&"é".repeat(200), 1).len(), 180 + 2);
        assert_eq!(le_cotacao(r#"[{"data":"30/12/2026","valor":"5.6812"}]"#), Some((5.6812, "30/12/2026".into())));
        assert_eq!(le_cotacao(r#"[{"data":"30/12/2026","valor":"0"}]"#), None);
        assert_eq!(le_cotacao("<html>"), None);
    }

    #[test]
    fn historico_conta_cada_arquivo_uma_vez() {
        let arq = std::env::temp_dir().join(format!("polpa-teste-{}.jsonl", std::process::id()));
        std::fs::write(&arq, "\n{\"sessao\":1,\"chave\":\"a.pdf|9\",\"paginas\":2,\"tokens\":100}\n{\"sessao\":2,\"chave\":\"a.pdf|9\",\"paginas\":2,\"tokens\":120}\n{\"sess").unwrap();
        let mut h = Historico::abre(arq.clone());
        h.registra("b.pdf|1".into(), 1, 50);
        h.registra("b.pdf|1".into(), 1, 50);
        for h in [&h, &Historico::abre(arq.clone())] { assert_eq!((h.resumo()["total"].as_u64(), h.linhas.len()), (Some(170), 3)); }
        assert_eq!(h.resumo()["sessao"], 50);
        assert_eq!(h.por_sessao()[1]["nomes"][0], "a.pdf");
        std::fs::remove_file(arq).unwrap();
    }
}
