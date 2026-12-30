//! O processo que converte: `polpa --worker`. Le um pedido JSON por linha e responde em JSON por linha.
//! Fica separado da janela para poder ser cancelado na hora e para uma falha dele nao derrubar o programa.
use docling::{ConversionStatus, DocumentConverter, PageRoute, ProgressKind, SourceDocument, pdf_page_count};
use serde_json::{Value, json};
use std::{io::{BufRead, Write}, path::Path, sync::Arc};

fn diz(v: Value) {
    let mut s = std::io::stdout().lock();
    let _ = writeln!(s, "{v}").and_then(|_| s.flush());
}

/// O Windows tem um DirectML antigo proprio; o do complemento precisa vir antes.
#[cfg(windows)]
fn usa_dlls_do_complemento() {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" { fn SetDllDirectoryW(pasta: *const u16) -> i32; }
    if let Some(p) = std::env::var_os("POLPA_DLLS") {
        let p: Vec<u16> = p.encode_wide().chain([0]).collect();
        unsafe { SetDllDirectoryW(p.as_ptr()); }
    }
}

pub fn worker() {
    #[cfg(windows)]
    usa_dlls_do_complemento();
    let mut pronto: Option<(String, DocumentConverter)> = None; // os modelos ficam carregados entre um arquivo e outro
    for l in std::io::stdin().lock().lines().map_while(Result::ok) {
        let t: Value = serde_json::from_str(&l).unwrap_or_default();
        let (arq, ocr) = (t["arq"].as_str().unwrap_or(""), t["ocr"].as_str().unwrap_or("auto"));
        if pronto.as_ref().is_none_or(|p| p.0 != ocr) {
            let c = DocumentConverter::new().compact_tables(true).reuse_pipeline(true).no_ocr(ocr == "nao").force_full_page_ocr(ocr == "sim")
                .progress_callback(Arc::new(|e| if let ProgressKind::PageCompleted { completed_pages, total_pages, .. } = e.kind {
                    diz(json!({"feitas": completed_pages, "paginas": total_pages}));
                }));
            pronto = Some((ocr.into(), c));
        }
        diz(converte(&pronto.as_ref().unwrap().1, Path::new(arq), ocr).unwrap_or_else(|e| json!({"erro": e})));
    }
}

fn converte(c: &DocumentConverter, arq: &Path, ocr: &str) -> Result<Value, &'static str> {
    let pdf = arq.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
    let bytes = std::fs::read(arq).map_err(|_| "nao_abre")?;
    if pdf {
        let n = pdf_page_count(&bytes, None).map_err(|e| if e.to_string().contains("password") { "senha" } else { "nao_abre" })?;
        diz(json!({"feitas": 0, "paginas": n}));
    } else {
        let z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).map_err(|_| "nao_abre")?;
        if ["META-INF/rights.xml", "META-INF/sinf.xml"].iter().any(|n| z.index_for_name(n).is_some()) { return Err("drm"); }
    }
    let r = SourceDocument::from_file(arq).map_err(|_| "nao_abre").and_then(|s| c.convert(s).map_err(|e| {
        eprintln!("{}: {e}", arq.display());
        if e.encryption().is_some() { "senha" } else { "falha" }
    }))?;
    let md = r.document.export_to_markdown();
    if md.replace("<!-- image -->", "").trim().is_empty() { return Err("vazio"); }
    // parse_score so existe em pagina com texto de verdade; sem ele, a pagina e uma imagem
    let escaneado = pdf && r.pages.iter().filter(|p| p.parse_score.is_none()).count() * 2 > r.pages.len();
    let lido = pdf && r.pages.iter().filter(|p| matches!(p.route, PageRoute::Ocr)).count() * 2 > r.pages.len();
    Ok(json!({"md": md, "ocr": lido || (pdf && ocr == "sim"), "escaneado": escaneado, "parcial": r.status != ConversionStatus::Success}))
}
