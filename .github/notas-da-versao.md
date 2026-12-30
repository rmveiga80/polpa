**Versão de teste.** O Polpa converte PDF, DOCX e EPUB em Markdown no seu computador, sem enviar os arquivos para a internet.

| Sistema | Arquivo |
|---|---|
| Windows 11 | `Polpa_VERSAO_x64-setup.exe` |
| Mac com chip Apple (M1 ou mais novo), macOS 14 ou superior | `Polpa_VERSAO_aarch64.dmg` |
| Linux Mint 22, Ubuntu 24.04 ou mais novos | `polpa_VERSAO_amd64.deb` |

**Na primeira vez**
- **Windows:** se aparecer um aviso azul, clique em **Mais informações** e em **Executar assim mesmo**.
- **Mac:** arraste o Polpa para **Aplicativos** e abra. Depois vá em **Ajustes do Sistema**, **Privacidade e Segurança**, **Abrir Mesmo Assim**.
- **Linux:** `sudo apt install ./polpa_VERSAO_amd64.deb`, na pasta do download.

Os avisos aparecem porque os instaladores ainda não têm assinatura digital.

**O que falta testar:** no Windows e no Mac, os testes foram feitos só em máquinas do GitHub. A conversão com placa NVIDIA ainda não foi confirmada em uma placa real. Conte os problemas em [Issues](https://github.com/rmveiga80/polpa/issues).

Baseado no [Docling](https://github.com/docling-project/docling) e no [docling.rs](https://github.com/docling-project/docling.rs), sem vínculo com eles. As licenças estão no menu **Ajuda** do programa.

---

**Test version.** Polpa converts PDF, DOCX and EPUB to Markdown on your own computer. Installers are unsigned, so Windows (**More info**, **Run anyway**) and macOS (**Privacy & Security**, **Open Anyway**) warn you the first time. NVIDIA conversion has not been confirmed on a real card yet.
