<picture>
  <source media="(prefers-color-scheme: dark)" srcset="marca/polpa-com-assinatura-escuro.svg">
  <img src="marca/polpa-com-assinatura-claro.svg" alt="Polpa. Converte PDF, DOCX e EPUB em Markdown" width="420">
</picture>

**O Polpa é baseado no [Docling](https://github.com/docling-project/docling)**, criado pela IBM Research e mantido pelo Docling Project (licença MIT), e no [docling.rs](https://github.com/docling-project/docling.rs), a versão dele em Rust, de Artem Kustikov (licença MIT). São eles que leem e convertem os documentos. O Polpa é um projeto independente, sem vínculo com a IBM nem com o Docling Project. Os demais créditos estão em [ORIGENS.md](ORIGENS.md).

Converte PDF, DOCX e EPUB em Markdown com o [Docling](https://github.com/docling-project/docling). A interface roda no próprio computador, e nenhum documento sai dele. A única consulta à internet durante o uso é a cotação do dólar, no Banco Central.

## Por que Polpa?

Polpa é a parte da fruta que se aproveita: tira-se a casca, fica o que alimenta. É também a massa de que se faz o papel.

O programa faz algo parecido com os documentos. Um PDF carrega páginas, imagens e formatação que pesam na hora de usar uma inteligência artificial. O Polpa tira essa casca e entrega o que interessa: o texto, em Markdown.

E há o som. Em boa parte do Brasil, "polpa" se fala igual a "poupa". Não é erro de português, é de propósito: menos casca, menos tokens.

### Why Polpa?

*Polpa* is Portuguese for pulp: the part of the fruit worth keeping once the peel is gone, and also the material paper is made from.

The app does something similar to documents. A PDF carries page images and formatting that weigh on an AI model. Polpa peels that away and keeps what matters: the text, in Markdown.

There is a pun, too. In much of Brazil, *polpa* sounds just like *poupa*, "it saves". Less peel, fewer tokens.

## A versão nova, em Rust

O Polpa está sendo refeito em Rust, na pasta [rust](rust/): um instalador só, sem Python e sem baixar nada depois, com os modelos incluídos. Funciona no Linux, no Windows 11 e no Mac com chip Apple (M1 ou mais novo, macOS 14 em diante). Para montar o `.deb`:

```bash
sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev   # além do Rust e do Node
git clone https://github.com/rmveiga80/polpa
polpa/rust/monta-deb.sh   # gera o .deb em polpa/rust/target
```

Nessa versão, os textos ficam sempre ao lado do original (pasta vira "nome - MD"), e a ajuda completa, com as licenças, está no botão **Ajuda**. A lista das bibliotecas usadas e seus textos de licença está em [rust/licencas.txt](rust/licencas.txt).

Os instaladores de Windows e Mac são montados e testados pelo GitHub, na ação [instaladores](.github/workflows/instaladores.yml). Eles ainda não têm assinatura digital, então o sistema mostra um aviso na primeira vez.

Com uma placa NVIDIA, a tela oferece um complemento opcional (2,2 GB no Linux, 390 MB no Windows) que passa parte da conversão de PDFs para ela. Ele não faz parte do Polpa: é baixado da NVIDIA, da Microsoft e do docling.rs só quando a pessoa pede, e as bibliotecas da NVIDIA e o DirectML da Microsoft têm licenças próprias, não livres.

O restante desta página descreve a versão atual, em Python.

## Instalar (Linux)

Precisa de Python 3.10 ou mais novo, `python3-venv` e cerca de 15 GB livres.

```bash
git clone https://github.com/rmveiga80/polpa
bash polpa/instalar_docling.sh "/pasta/do/disco"
```

O instalador cria `/pasta/do/disco/Docling`, copia os programas para lá e põe o atalho **Polpa** no menu e na área de trabalho. Com Chrome, Chromium, Brave ou Edge, ele abre em janela própria; sem eles, no navegador padrão. O botão **Escolher pasta** depende do `zenity` ou do `kdialog`.

## Onde ficam os textos

| Entrada | Saída |
|---|---|
| Arquivos ou pastas arrastados para a tela | Pasta `CONVERTIDOS`, com as mesmas subpastas |
| Caminho de um arquivo | Ao lado do original |
| Pasta | Pasta nova com " - MD" no nome; o que já foi convertido é pulado |

As imagens não entram no `.md`. PDFs escaneados passam por OCR. EPUB com DRM não é convertido. Confira valores e quantidades com o original.

## Tokens poupados e valor em dinheiro

A tela soma os tokens poupados na sessão (de abrir até **Encerrar**) e desde sempre, com um histórico por sessão. É uma estimativa por uso do texto no lugar do PDF:

- **PDF com texto:** cerca de 1.560 tokens por página, o custo da imagem que o Claude [recebe junto com o texto](https://platform.claude.com/docs/en/build-with-claude/pdf-support). Nos modelos de resolução alta, a economia pode ser maior.
- **PDF escaneado:** o mesmo valor, menos os tokens do texto lido por OCR. Se der negativo, conta zero.
- **DOCX e EPUB:** zero, porque já iriam só como texto.

O valor aparece em reais na tela em português e em dólares na tela em inglês. Ele usa o [preço de entrada da API do Claude](https://platform.claude.com/docs/en/about-claude/pricing), por padrão o do Opus 5.6 (US$ 4 por milhão de tokens); o modelo se escolhe na própria tela. A cotação é a do dólar comercial de venda do [Banco Central](https://dadosabertos.bcb.gov.br/dataset/1-taxa-de-cambio---livre---dolar-americano-venda---diario), consultada ao abrir e ao longo do dia. Sem internet, vale a última, guardada em `cotacao.json`. Também dá para digitar outra, que fica valendo até você voltar para a do dia. Numa assinatura não se paga por token, então a economia vira limite de uso, não dinheiro. Os preços são de 30/12/2026 e ficam em `PRECOS`, no `fonte/pagina.html`.

No total, cada arquivo (mesmo nome e tamanho) conta uma vez; na sessão, aparece sempre que for convertido. O histórico fica em `historico_tokens.jsonl`, na pasta `Docling`; apagar esse arquivo zera a soma. Conversões anteriores ao contador entram quando o original ainda está na pasta de onde saiu a pasta " - MD".

Se uma versão antiga ainda estiver aberta, abrir o programa novo encerra a antiga, a não ser que ela esteja convertendo.

## Estrutura

No GitHub:

```
pdf_para_md.py          programa com a interface (gerado pelo montar.py)
lote_pdf2md.py          conversão em lote pelo terminal, só PDF
instalar_docling.sh     instala o Docling e o programa
requirements.txt        versões usadas
versoes-testadas.txt    todas as dependências do teste
montar.py               junta fonte/ em pdf_para_md.py
fonte/                  código, página e fontes; edite aqui
rust/                   versão nova, em Rust
marca/                  logomarca do Polpa em SVG
original/docling        código oficial do Docling, na versão usada
ORIGENS.md              origem e licença de cada componente
```

No computador, depois de instalar:

```
Docling/
  pdf_para_md.py  lote_pdf2md.py  pdf2md.sh
  venv/           Docling e dependências, cerca de 7 GB
  cache/          modelos baixados
  CONVERTIDOS/    textos dos arquivos soltos na tela
  historico_tokens.jsonl  soma dos tokens poupados
```

`venv`, `cache`, livros e textos convertidos não vão para o GitHub.

## Licença

[Apache 2.0](LICENSE). O nome Polpa e a logomarca não fazem parte da licença. Os componentes de terceiros mantêm as suas, listadas em [ORIGENS.md](ORIGENS.md).
