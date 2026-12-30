# Origens e licenças

O Polpa é baseado no **[Docling](https://github.com/docling-project/docling)**, criado pela IBM Research e mantido pelo Docling Project (licença MIT). Quem lê e converte os documentos é o **[docling.rs](https://github.com/docling-project/docling.rs)**, a versão do Docling em Rust, de Artem Kustikov (licença MIT), com os modelos do Docling. O código deles não foi alterado nem copiado para cá.

O Polpa é um projeto independente, sem vínculo com a IBM nem com o Docling Project.

## Componentes

| Componente | Versão | Papel | Licença |
|---|---|---|---|
| [docling.rs](https://github.com/docling-project/docling.rs) | 2.127.1 | Conversão dos documentos | MIT |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | 1.31.0 | Execução dos modelos | MIT |
| [Tauri](https://github.com/tauri-apps/tauri) | 2.13.1 | Janela e instaladores | MIT ou Apache-2.0 |
| Bibliotecas do Visual C++, só no Windows | a do compilador | Exigidas pelo ONNX Runtime | Licença do Visual Studio, que permite distribuí-las |
| Fontes Familjen Grotesk e Literata | | Tipografia, em `rust/fontes/` | SIL OFL 1.1 |

As demais bibliotecas em Rust estão em `rust/Cargo.lock`. Os textos completos de licença estão em [rust/licencas.txt](rust/licencas.txt) e no menu **Ajuda** do programa.

## Modelos

Vão dentro do instalador, na versão ONNX publicada pelo docling.rs. As revisões estão em [rust/licencas/modelos-NOTICE.md](rust/licencas/modelos-NOTICE.md).

| Modelo | Papel | Licença |
|---|---|---|
| [docling-layout-heron](https://huggingface.co/docling-project/docling-layout-heron) | Partes da página | Apache-2.0 |
| [TableFormer](https://huggingface.co/docling-project/docling-models) | Tabelas | CDLA-Permissive-2.0 e Apache-2.0 |
| PP-OCRv6, do [PaddleOCR](https://github.com/PaddlePaddle/PaddleOCR) e do [RapidOCR](https://github.com/RapidAI/RapidOCR) | OCR de páginas escaneadas | Apache-2.0 |

## Complemento NVIDIA

É opcional, não faz parte do Polpa e só é baixado quando a pessoa pede. As bibliotecas CUDA e cuDNN, da NVIDIA, e o DirectML, da Microsoft, têm licenças próprias, não livres.
