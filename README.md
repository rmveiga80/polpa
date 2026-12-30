<picture>
  <source media="(prefers-color-scheme: dark)" srcset="marca/polpa-com-assinatura-escuro.svg">
  <img src="marca/polpa-com-assinatura-claro.svg" alt="Polpa. Converte PDF, DOCX e EPUB em Markdown" width="420">
</picture>

**O Polpa é baseado no [Docling](https://github.com/docling-project/docling)**, criado pela IBM Research e mantido pelo Docling Project (licença MIT), e no [docling.rs](https://github.com/docling-project/docling.rs), a versão dele em Rust, de Artem Kustikov (licença MIT). São eles que leem e convertem os documentos. O Polpa é um projeto independente, sem vínculo com a IBM nem com o Docling Project. Os demais créditos estão em [ORIGENS.md](ORIGENS.md).

O Polpa é um programa para Linux, Windows 11 e Mac com chip Apple (M1 ou mais novo, macOS 14 em diante). Ele converte PDF, DOCX e EPUB em Markdown no próprio computador, e nenhum documento sai dele. O instalador já traz tudo, inclusive os modelos. A internet só é usada para a cotação do dólar, no Banco Central, e para baixar o complemento NVIDIA, se a pessoa pedir.

## Instalar

**Baixe o Polpa 0.3.0 (versão de teste):**

| Sistema | Baixar |
|---|---|
| Windows 11 | [Polpa_0.3.0_x64-setup.exe](https://github.com/rmveiga80/polpa/releases/download/v0.3.0/Polpa_0.3.0_x64-setup.exe) (256 MB) |
| Mac com chip Apple (M1 ou mais novo), macOS 14 em diante | [Polpa_0.3.0_aarch64.dmg](https://github.com/rmveiga80/polpa/releases/download/v0.3.0/Polpa_0.3.0_aarch64.dmg) (308 MB) |
| Linux Mint 22, Ubuntu 24.04 ou mais novos | [polpa_0.3.0_amd64.deb](https://github.com/rmveiga80/polpa/releases/download/v0.3.0/polpa_0.3.0_amd64.deb) (275 MB) |

Todas as versões ficam em [Releases](https://github.com/rmveiga80/polpa/releases). Os instaladores ainda não têm assinatura digital, então o Windows e o Mac mostram um aviso na primeira vez.

- **Linux:** `sudo apt install ./polpa_0.3.0_amd64.deb`, na pasta do download.
- **Windows 11:** abra o instalador. No aviso azul, clique em **Mais informações** e em **Executar assim mesmo**.
- **Mac:** arraste o Polpa para **Aplicativos** e abra. Depois vá em **Ajustes do Sistema**, **Privacidade e Segurança**, **Abrir Mesmo Assim**.

## Por que Polpa?

Polpa é a parte da fruta que se aproveita: tira-se a casca, fica o que alimenta. É também a massa de que se faz o papel.

O programa faz algo parecido com os documentos. Um PDF carrega páginas, imagens e formatação que pesam na hora de usar uma inteligência artificial. O Polpa tira essa casca e entrega o que interessa: o texto, em Markdown.

E há o som. Em boa parte do Brasil, "polpa" se fala igual a "poupa". Não é erro de português, é de propósito: menos casca, menos tokens.

### Why Polpa?

*Polpa* is Portuguese for pulp: the part of the fruit worth keeping once the peel is gone, and also the material paper is made from.

The app does something similar to documents. A PDF carries page images and formatting that weigh on an AI model. Polpa peels that away and keeps what matters: the text, in Markdown.

There is a pun, too. In much of Brazil, *polpa* sounds just like *poupa*, "it saves". Less peel, fewer tokens.

## Usar

Arraste arquivos ou uma pasta para a janela, ou cole um caminho e clique em **Converter**. A ajuda completa, em português e inglês, está no botão **Ajuda**.

| Entrada | Saída |
|---|---|
| Arquivo | Ao lado do original, com final `.md` |
| Pasta | Pasta nova com " - MD" no nome e as mesmas subpastas; o que já foi convertido é pulado |
| Algo em um lugar protegido | Pasta `Polpa`, na pasta pessoal |

As imagens não entram no `.md`. PDFs escaneados passam por OCR. EPUB com DRM não é convertido. Confira valores e quantidades com o original.

## Placa NVIDIA

Com uma placa NVIDIA, a tela oferece um complemento opcional (2,2 GB no Linux, 390 MB no Windows) que passa parte da conversão de PDFs para ela e mostra o uso da placa. Ele não faz parte do Polpa: é baixado da NVIDIA, da Microsoft e do docling.rs só quando a pessoa pede, e as bibliotecas da NVIDIA e o DirectML da Microsoft têm licenças próprias, não livres.

## Tokens poupados e valor em dinheiro

A tela soma os tokens poupados na sessão e desde sempre, com um histórico por sessão. É uma estimativa por uso do texto no lugar do PDF:

- **PDF com texto:** cerca de 1.560 tokens por página, o custo da imagem que o Claude [recebe junto com o texto](https://platform.claude.com/docs/en/build-with-claude/pdf-support). Nos modelos de resolução alta, a economia pode ser maior.
- **PDF escaneado:** o mesmo valor, menos os tokens do texto lido por OCR. Se der negativo, conta zero.
- **DOCX e EPUB:** zero, porque já iriam só como texto.

O valor aparece em reais na tela em português e em dólares na tela em inglês, pelo [preço de entrada da API do Claude](https://platform.claude.com/docs/en/about-claude/pricing) para o modelo escolhido na tela. A cotação é a do dólar comercial de venda do [Banco Central](https://dadosabertos.bcb.gov.br/dataset/1-taxa-de-cambio---livre---dolar-americano-venda---diario); sem internet, vale a última guardada, e também dá para digitar outra. Numa assinatura não se paga por token, então a economia vira limite de uso, não dinheiro. Os preços são de 30/12/2026 e ficam em `PRECOS`, no `rust/pagina.html`.

## Montar a partir do código

No Linux, para gerar o `.deb`:

```bash
sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev   # além do Rust e do Node
git clone https://github.com/rmveiga80/polpa
polpa/rust/monta-deb.sh   # gera o .deb em polpa/rust/target
```

Os três instaladores são montados e testados pelo GitHub, na ação [instaladores](.github/workflows/instaladores.yml), e publicados pela ação [publicar](.github/workflows/publicar.yml), que só roda quando alguém pede.

```
rust/         programa, tela, ajuda, fontes e licenças
marca/        logomarca do Polpa em SVG
ORIGENS.md    origem e licença de cada componente
```

A primeira versão, em Python, saiu do repositório em 30/12/2026 e continua no [histórico](https://github.com/rmveiga80/polpa/tree/122defaf124eb64829dabbe81986ec4e256ba4d5).

## Licença

[Apache 2.0](LICENSE). O nome Polpa e a logomarca não fazem parte da licença. Os componentes de terceiros mantêm as suas, listadas em [ORIGENS.md](ORIGENS.md).
