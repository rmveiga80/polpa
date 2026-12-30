# Origens e licenças

Este projeto é uma interface para o **Docling**, criado pela IBM Research e mantido pelo Docling Project. Quem lê e converte os documentos é o Docling. O código dele não foi alterado nem copiado para cá.

## Código original

`original/docling` aponta para o repositório oficial, no commit exato da versão 2.159.2 (`1e2a394`). No GitHub, clique na pasta para abrir o original nesse ponto. Para baixar também para o computador:

```bash
git submodule update --init --depth 1
```

O programa não usa essa pasta: ela serve para consulta. O que roda é o pacote publicado, instalado pelo `instalar_docling.sh`.

## Componentes

| Componente | Versão | Papel | Licença |
|---|---|---|---|
| [docling](https://github.com/docling-project/docling) | 2.159.2 | Conversão dos documentos | MIT |
| [docling-core](https://github.com/docling-project/docling-core) | 2.110.0 | Estrutura do documento e saída em Markdown | MIT |
| [docling-ibm-models](https://github.com/docling-project/docling-ibm-models) | 4.0.6 | Uso dos modelos de página e tabela | MIT |
| [docling-parse](https://github.com/docling-project/docling-parse) | 7.29.1 | Leitura do texto do PDF | MIT |
| [pypdfium2](https://github.com/pypdfium2-team/pypdfium2) | 5.16.1 | Abertura de PDFs | BSD-3-Clause, Apache-2.0 e outras |
| [RapidOCR](https://github.com/RapidAI/RapidOCR) | 3.10.1 | OCR de páginas escaneadas | Apache-2.0 |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) | 1.32.0 | Execução do OCR | MIT |
| [PyTorch](https://github.com/pytorch/pytorch) | 2.16.0 | Execução dos modelos | BSD-3-Clause e outras |

A lista completa está em `versoes-testadas.txt`.

## Modelos

São baixados do Hugging Face na primeira conversão e ficam em `cache/huggingface`.

| Modelo | Revisão testada | Licença |
|---|---|---|
| [docling-layout-heron](https://huggingface.co/docling-project/docling-layout-heron) | `8f39ad3` | Apache-2.0 |
| [docling-models](https://huggingface.co/docling-project/docling-models) | `fc0f2d4` | CDLA-Permissive-2.0 |

## O que é próprio deste projeto

`fonte/`, `montar.py`, `pdf_para_md.py`, `lote_pdf2md.py` e `instalar_docling.sh`. As fontes tipográficas em `fonte/fontes/` são de terceiros, com licença SIL OFL 1.1.
