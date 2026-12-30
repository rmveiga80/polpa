//! Complemento opcional: converte PDF com a placa NVIDIA. So baixa quando a pessoa pede, direto da NVIDIA e da
//! Microsoft (pelo PyPI e pelo NuGet) e do docling.rs, porque a licenca da NVIDIA nao permite trata-lo como parte de um programa livre.
use serde_json::{Value, json};
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use sha2::{Digest, Sha256};
use std::{fs, io::{Error, Read, Result, Write}, path::{Path, PathBuf}, sync::Mutex};

type Pacote = (&'static str, u64, &'static str);
#[cfg(not(target_os = "macos"))]
const MODELO: Pacote = ("https://github.com/docling-project/docling.rs/releases/download/models-v1/layout_heron.onnx", 172208540, "4f6125ab049d2844c85f13f3d9db527c6aeee88e5da2cf15e08379d456ad55d2");

/// CUDA 12, que serve da GTX 900 em diante.
#[cfg(target_os = "linux")]
mod sistema {
    pub const DRIVER_MINIMO: u32 = 525;
    pub const LICENCA: &str = "NVIDIA";
    pub const PACOTES: &[super::Pacote] = &[
        ("https://files.pythonhosted.org/packages/94/fd/59bee7cffaa435da44fefdeb63e29c61de4dbfa4b279852f59cd02c042ae/onnxruntime_gpu-1.26.0-cp312-cp312-manylinux_2_27_x86_64.manylinux_2_28_x86_64.whl", 276971796, "3c01119ed4d9449d60367fa8ccffcd02bd3fe736754284e4b198d131f54edad6"),
        ("https://files.pythonhosted.org/packages/b0/d4/61e0dbc4673928440c8be78293ae2eb8c485889d29e71b09cc3041934c59/nvidia_cudnn_cu12-9.29.0.40-py3-none-manylinux_2_27_x86_64.whl", 722408951, "d9b9184290e7f9997bcd7ccaef4e992f7f736e0717755bbd6002afac611e97aa"),
        ("https://files.pythonhosted.org/packages/7b/ea/9b6c36aef90766eebb4763aded157039e797ae9789c9c216e960d1d3cd47/nvidia_cublas_cu12-12.9.3.13-py3-none-manylinux_2_27_x86_64.whl", 581217458, "d7d51055f161b317c7105ddaae90e71eda059026074ffef93cf7cde2886bfe72"),
        ("https://files.pythonhosted.org/packages/95/f4/61e6996dd20481ee834f57a8e9dca28b1869366a135e0d42e2aa8493bdd4/nvidia_cufft_cu12-11.4.1.4-py3-none-manylinux2014_x86_64.manylinux_2_17_x86_64.whl", 200877592, "c67884f2a7d276b4b80eb56a79322a95df592ae5e765cf1243693365ccab4e28"),
        ("https://files.pythonhosted.org/packages/31/44/193a0e171750ca9f8320626e8a1f2381e4077a65e69e2fb9708bd479e34a/nvidia_curand_cu12-10.3.10.19-py3-none-manylinux_2_27_x86_64.whl", 68295626, "49b274db4780d421bd2ccd362e1415c13887c53c214f0d4b761752b8f9f6aa1e"),
        ("https://files.pythonhosted.org/packages/bc/46/a92db19b8309581092a3add7e6fceb4c301a3fd233969856a8cbf042cd3c/nvidia_cuda_runtime_cu12-12.9.79-py3-none-manylinux2014_x86_64.manylinux_2_17_x86_64.whl", 3493179, "25bba2dfb01d48a9b59ca474a1ac43c6ebf7011f1b0b8cc44f54eb6ac48a96c3"),
        ("https://files.pythonhosted.org/packages/46/0c/c75bbfb967457a0b7670b8ad267bfc4fffdf341c074e0a80db06c24ccfd4/nvidia_nvjitlink_cu12-12.9.86-py3-none-manylinux2010_x86_64.manylinux_2_12_x86_64.whl", 39748338, "e3f1171dbdc83c5932a45f0f4c99180a70de9bd2718c1ab77d14104f6d7147f9"),
        ("https://files.pythonhosted.org/packages/b8/85/e4af82cc9202023862090bfca4ea827d533329e925c758f0cde964cb54b7/nvidia_cuda_nvrtc_cu12-12.9.86-py3-none-manylinux2010_x86_64.manylinux_2_12_x86_64.whl", 89568129, "210cf05005a447e29214e9ce50851e83fc5f4358df8b453155d5e1918094dcb4"),
        super::MODELO,
    ];
    /// Bibliotecas que vem nos pacotes e o Polpa nao usa.
    const SOBRAS: [&str; 5] = ["pybind", "tensorrt", ".alt.", "libnvblas", "libcufftw"];
    pub fn serve(caminho: &str) -> bool { caminho.contains(".so") && !SOBRAS.iter().any(|s| caminho.contains(s)) }

    /// Nome da placa e versao do driver, que o proprio driver da NVIDIA publica em /proc.
    pub fn placa() -> (Option<String>, u32) {
        let nome = std::fs::read_dir("/proc/driver/nvidia/gpus").into_iter().flatten().flatten().find_map(|e| super::le_modelo(&std::fs::read_to_string(e.path().join("information")).ok()?));
        (nome, super::le_driver(&std::fs::read_to_string("/proc/driver/nvidia/version").unwrap_or_default()))
    }
}

/// DirectML, da Microsoft. shortcut: oferecido so para NVIDIA; ele tambem serve para AMD e Intel, se alguem pedir.
#[cfg(windows)]
mod sistema {
    pub const DRIVER_MINIMO: u32 = 0;
    pub const LICENCA: &str = "Microsoft";
    pub const PACOTES: &[super::Pacote] = &[
        ("https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime.directml/1.24.4/microsoft.ml.onnxruntime.directml.1.24.4.nupkg", 12458649, "57e9f11b73437bef7a309496135d4c1f96b1a8e9ddba60013fa27bfc1d788681"),
        ("https://api.nuget.org/v3-flatcontainer/microsoft.ai.directml/1.15.4/microsoft.ai.directml.1.15.4.nupkg", 202292617, "4e7cb7ddce8cf837a7a75dc029209b520ca0101470fcdf275c1f49736a3615b9"),
        super::MODELO,
    ];
    pub fn serve(caminho: &str) -> bool { (caminho.contains("win-x64/") || caminho.contains("x64-win/")) && caminho.ends_with(".dll") && !caminho.contains("Debug") }

    /// As placas de video que o Windows registra.
    pub fn placa() -> (Option<String>, u32) {
        let classe = winreg::HKLM.open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}");
        (classe.ok().and_then(|c| c.enum_keys().flatten().find_map(|k| c.open_subkey(k).ok()?.get_value::<String, _>("DriverDesc").ok().filter(|n| n.contains("NVIDIA")))), 0)
    }
}

/// Nos Macs com chip Apple nao ha placa NVIDIA.
#[cfg(target_os = "macos")]
mod sistema {
    pub const DRIVER_MINIMO: u32 = 0;
    pub const LICENCA: &str = "";
    pub const PACOTES: &[super::Pacote] = &[];
    pub fn serve(_: &str) -> bool { false }
    pub fn placa() -> (Option<String>, u32) { (None, 0) }
}
use sistema::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Fase { Fora, Baixando, Cancelando, Testando, Ligado, Erro(&'static str) }

pub struct Nvidia { pub pasta: PathBuf, placa: Option<String>, driver: u32, m: Mutex<(Fase, u64)>, medidor: Mutex<Option<Medidor>> }

impl Nvidia {
    pub fn abre(pasta: PathBuf) -> Self {
        let (placa, driver) = placa();
        // sem a placa (trocou de computador ou de driver), o complemento fica guardado, mas desligado
        let fase = if placa.is_some() && pasta.join("ligado").exists() { Fase::Ligado } else { Fase::Fora };
        Self { pasta, placa, driver, m: Mutex::new((fase, 0)), medidor: Mutex::new(None) }
    }
    pub fn fase(&self) -> Fase { self.m.lock().unwrap().0 }
    pub fn muda(&self, f: Fase) { self.m.lock().unwrap().0 = f; }

    pub fn json(&self) -> Value {
        let (fase, feito) = *self.m.lock().unwrap();
        let (nome, erro) = match fase { Fase::Fora => ("fora", ""), Fase::Baixando => ("baixando", ""), Fase::Cancelando => ("cancelando", ""), Fase::Testando => ("testando", ""), Fase::Ligado => ("ligado", ""), Fase::Erro(e) => ("erro", e) };
        json!({"placa": self.placa, "driver_antigo": self.driver < DRIVER_MINIMO, "fase": nome, "erro": erro, "pct": feito * 100 / total().max(1), "tamanho": total(), "licenca": LICENCA})
    }

    /// Reserva o complemento para baixar; false se nao ha placa que sirva ou se ja esta em andamento.
    pub fn comeca(&self) -> bool {
        let mut m = self.m.lock().unwrap();
        let pode = self.placa.is_some() && self.driver >= DRIVER_MINIMO && matches!(m.0, Fase::Fora | Fase::Erro(_));
        if pode { *m = (Fase::Baixando, 0); }
        pode
    }

    /// Baixa, confere e abre cada pacote. Os que ja estavam prontos sao pulados, entao da para continuar depois de uma queda.
    pub fn baixa(&self) -> Result<()> {
        fs::create_dir_all(&self.pasta)?;
        for &(url, tamanho, soma) in PACOTES {
            let nome = url.rsplit('/').next().unwrap();
            let (pronto, tmp) = (self.pasta.join(format!("{nome}.ok")), self.pasta.join("parcial"));
            if pronto.exists() { self.m.lock().unwrap().1 += tamanho; continue; }
            // sem limite de tempo total: sao gigabytes
            let r = ureq::get(url).config().tls_config(crate::contas::certificados()).timeout_connect(Some(std::time::Duration::from_secs(30))).build().call().map_err(Error::other)?;
            self.copia(r.into_body().into_reader(), &tmp, soma)?;
            if nome.ends_with(".onnx") { fs::rename(&tmp, self.pasta.join(nome))?; } else { extrai(&tmp, &self.pasta, nome)?; fs::remove_file(&tmp)?; }
            fs::write(pronto, "")?;
        }
        Ok(())
    }

    fn copia(&self, mut de: impl Read, para: &Path, soma: &str) -> Result<()> {
        let (mut f, mut h, mut b) = (fs::File::create(para)?, Sha256::new(), vec![0; 1 << 20]);
        loop {
            let n = de.read(&mut b)?;
            if n == 0 { break; }
            f.write_all(&b[..n])?;
            h.update(&b[..n]);
            let mut m = self.m.lock().unwrap();
            if m.0 != Fase::Baixando { return Err(Error::other("cancelado")); }
            m.1 += n as u64;
        }
        if h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>() != soma { return Err(Error::other("o arquivo veio diferente do esperado")); }
        Ok(())
    }

    pub fn liga(&self) -> Result<()> { fs::write(self.pasta.join("ligado"), "")?; self.muda(Fase::Ligado); Ok(()) }

    /// Apaga o complemento. As marcas saem primeiro: no Windows, uma biblioteca em uso pode sobrar.
    pub fn remove(&self) {
        for e in fs::read_dir(&self.pasta).into_iter().flatten().flatten().filter(|e| e.file_name() == "ligado" || e.path().extension().is_some_and(|x| x == "ok")) { let _ = fs::remove_file(e.path()); }
        if let Err(e) = fs::remove_dir_all(&self.pasta) { eprintln!("complemento nao apagado: {e}"); }
        self.muda(Fase::Fora);
    }

    /// Quanto da placa esta em uso agora, em %. E da placa inteira, com os outros programas.
    pub fn uso(&self) -> Option<u32> {
        let mut m = self.medidor.lock().unwrap();
        if m.is_none() { *m = Medidor::abre(); }
        m.as_ref()?.uso()
    }
    /// Fecha o medidor, que impediria a placa de notebook de adormecer.
    pub fn larga_medidor(&self) { *self.medidor.lock().unwrap() = None; }

    /// O que o processo de conversao precisa para usar a placa.
    pub fn ambiente(&self) -> [(&'static str, PathBuf); 4] {
        let (ep, pasta) = if cfg!(windows) { ("directml", "POLPA_DLLS") } else { ("cuda", "LD_LIBRARY_PATH") };
        [("DOCLING_RS_EP", ep.into()), (pasta, self.pasta.clone()), ("ORT_DYLIB_PATH", self.pasta.join(format!("{DLL_PREFIX}onnxruntime{DLL_SUFFIX}"))), ("DOCLING_LAYOUT_ONNX", self.pasta.join("layout_heron.onnx"))]
    }
}

/// A NVML, que vem com o driver da NVIDIA. shortcut: mede a primeira placa; com duas ou mais, achar a que o CUDA escolheu
struct Medidor { nvml: libloading::Library, placa: usize }

impl Medidor {
    fn abre() -> Option<Self> {
        unsafe {
            let nvml = libloading::Library::new(if cfg!(windows) { "nvml.dll" } else { "libnvidia-ml.so.1" }).ok()?;
            if nvml.get::<unsafe extern "C" fn() -> i32>(b"nvmlInit_v2").ok()?() != 0 { return None; }
            let mut m = Self { nvml, placa: 0 }; // daqui em diante, o Drop fecha
            let r = m.nvml.get::<unsafe extern "C" fn(u32, *mut usize) -> i32>(b"nvmlDeviceGetHandleByIndex_v2").ok()?(0, &mut m.placa);
            (r == 0).then_some(m)
        }
    }
    fn uso(&self) -> Option<u32> {
        let mut u = [0u32; 2]; // placa e memoria
        let r = unsafe { self.nvml.get::<unsafe extern "C" fn(usize, *mut u32) -> i32>(b"nvmlDeviceGetUtilizationRates").ok()?(self.placa, u.as_mut_ptr()) };
        (r == 0).then_some(u[0])
    }
}
impl Drop for Medidor {
    fn drop(&mut self) { unsafe { if let Ok(f) = self.nvml.get::<unsafe extern "C" fn() -> i32>(b"nvmlShutdown") { f(); } } }
}

fn total() -> u64 { PACOTES.iter().map(|p| p.1).sum() }

/// So as bibliotecas e as licencas, todas soltas na mesma pasta. O nome sai sem caminho, entao nada escapa dela.
fn extrai(whl: &Path, pasta: &Path, pacote: &str) -> Result<()> {
    let mut z = zip::ZipArchive::new(fs::File::open(whl)?)?;
    for i in 0..z.len() {
        let mut a = z.by_index(i)?;
        let caminho = a.name()?.to_string();
        let nome = caminho.rsplit('/').next().unwrap();
        let destino = if serve(&caminho) {
            if nome.starts_with("libonnxruntime.so") { "libonnxruntime.so".into() } else { nome.to_string() }
        } else if nome.to_lowercase().starts_with("licen") || nome == "ThirdPartyNotices.txt" { format!("{}-{nome}", pacote.split('-').next().unwrap()) } else { continue };
        std::io::copy(&mut a, &mut fs::File::create(pasta.join(destino))?)?;
    }
    Ok(())
}

#[cfg(any(test, target_os = "linux"))]
fn le_modelo(s: &str) -> Option<String> { s.lines().find_map(|l| l.strip_prefix("Model:")).map(|m| m.trim().to_string()) }
#[cfg(any(test, target_os = "linux"))]
fn le_driver(s: &str) -> u32 { s.split_whitespace().filter(|p| p.contains('.')).find_map(|p| p.split('.').next()?.parse().ok()).unwrap_or(0) }

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_que_o_driver_publica() {
        assert_eq!(le_modelo("Model: \t\t NVIDIA GeForce GTX 1060 6GB\nIRQ:   \t\t 130\n").as_deref(), Some("NVIDIA GeForce GTX 1060 6GB"));
        assert_eq!(le_driver("NVRM version: NVIDIA UNIX x86_64 Kernel Module  535.183.01  Sun May 12 19:39:15 UTC 2024\nGCC version:  gcc version 13.2.0"), 535);
        assert_eq!(le_driver("NVRM version: NVIDIA UNIX Open Kernel Module for x86_64  580.95.05  Release Build"), 580);
        assert_eq!(le_driver(""), 0);
    }

    /// Baixa o complemento de verdade em POLPA_PASTA: cargo test -- --ignored
    #[test]
    #[ignore]
    fn baixa_tudo() {
        let n = Nvidia { pasta: std::env::var("POLPA_PASTA").unwrap().into(), placa: None, driver: 0, m: Mutex::new((Fase::Baixando, 0)), medidor: Mutex::new(None) };
        n.baixa().unwrap();
        assert_eq!(n.json()["pct"], 100);
        for (_, p) in &n.ambiente()[1..] { assert!(p.exists(), "{p:?}"); }
    }

    #[test]
    fn copia_confere_a_soma_e_para_quando_cancelada() {
        let n = Nvidia { pasta: std::env::temp_dir(), placa: None, driver: 0, m: Mutex::new((Fase::Baixando, 0)), medidor: Mutex::new(None) };
        let arq = std::env::temp_dir().join(format!("polpa-teste-nv-{}", std::process::id()));
        let soma = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"; // "abc"
        assert!(n.copia(&b"abc"[..], &arq, soma).is_ok());
        assert!(n.copia(&b"abd"[..], &arq, soma).is_err());
        n.muda(Fase::Fora);
        assert!(n.copia(&b"abc"[..], &arq, soma).is_err());
        fs::remove_file(arq).unwrap();
    }
}
