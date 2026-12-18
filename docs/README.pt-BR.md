<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">O estúdio automatizado para Shorts e vídeo longo.</h3>

<p align="center">VidPilot transforma o material, sozinho, em vídeo terminado e pronto para publicar: analisa, escolhe os momentos, corta, legendas, estiliza e exporta — com o título, a descrição e as palavras-chave com que publicar. Um motor Rust, dois apps: <b>Windows</b> e <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Compila%C3%A7%C3%A3o&labelColor=000000" alt="Status da compilação" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licença: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Plataformas-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Plataformas: Windows e Android" />
</p>

> **Outros idiomas:** a lista dos 27 idiomas está na [versão em inglês](../README.md).

## Para que serve o VidPilot

- **Shorts, Reels, TikTok — feitos a partir do seu material longo.** O motor assiste ao material por conta própria: transcreve o que foi dito, encontra os momentos mais fortes, mantém cada rosto no quadro com reenquadramento automático, corta as pausas e as palavras de preenchimento, e pode montar a edição no ritmo de uma música.
- **Vídeo longo, pronto automaticamente.** O mesmo fluxo produz um vídeo completo: corte, legendas, visuais, exportação — até 4K 60.
- **Um pacote pronto para publicar com cada vídeo.** Um título, uma descrição e palavras-chave gerados que saem junto com o arquivo pronto.

> [!NOTE]
> **Onde o projeto está:** o motor e o pipeline de análise por baixo de tudo isso já existem (veja *Status*); a orquestração de um clique e os metadados de publicação gerados automaticamente estão em desenvolvimento ativo — essa é a folha de rota deste projeto, e a direção que cada mudança aqui serve.

## Destaques

- 🚫 **Sem marcas d'água. Sem conta. Sem upload.** Seu material nunca sai do seu disco: tudo roda na sua máquina, offline, IA incluída.
- 🤖 **Um motor que edita sozinho.** Momentos encontrados, pessoas rastreadas e enquadradas, pausas e preenchimentos cortados, batidas seguidas — um clique encadeia tudo no vídeo pronto (em desenvolvimento nos dois apps).
- 💬 **Legendas automáticas** no idioma que você fala, com estilo e na linha do tempo, com destaque palavra por palavra.
- 🗣️ **Texto em fala e clonagem de voz** localmente, ou uma voz retirada do seu ruído com isolamento e limpeza de voz.
- 🧍 **Remoção de fundo, chroma key, máscaras** — pessoas e objetos recortados por você, no aparelho.
- ✨ **Mais de 100 efeitos, filtros e transições, 25 efeitos sonoros**, keyframes com editor de curvas, rampas e curvas de velocidade.
- ✂️ **Corte exato ao quadro:** multitrilha, múltiplas linhas do tempo, ripple, linha do tempo magnética, desfazer em cada edição.
- 📤 **Exportação:** H.264, HEVC, AV1 nos encoders da própria máquina, até 4K 60 10 bits.
- 🤝 **Scriptável de ponta a ponta:** um servidor MCP embutido (`concat --mcp`, [docs/MCP.md](MCP.md)) permite que o Claude e outros agentes de IA editem projetos diretamente, além de uma API JSON-RPC e uma CLI.

## Status

| Pronto | Em andamento |
| --- | --- |
| Um motor Rust, dois apps publicados (Windows, Android) — editor completo + o pipeline de análise automatizada (transcrição, momentos, pessoas/reenquadramento, batidas, pausas, preenchimentos) | O fluxo de produção de um clique nas duas interfaces |
| As superfícies de automação: servidor MCP, API JSON-RPC, CLI, modelos de projeto | Título, descrição e palavras-chave gerados automaticamente |
| 27 idiomas, local primeiro, modelos de IA offline | O pacote de publicação / ajuda com o upload |

## Compilar do código-fonte

Você precisa de Rust 1.95 ou mais novo (veja `rust-version` em `src/Cargo.toml`), das bibliotecas de desenvolvimento do FFmpeg 7+, do cmake e de um compilador C++.

```sh
cd src
cargo run -p concat          # a janela do app
cargo test                    # a suíte de testes
```

Para Android: o motor é compilado em cruz com `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` e `scripts/android-libs.sh`, depois `android-native/build-rust.sh` e `./gradlew assembleRelease` — veja `android-native/README.md`.

Se você mudar texto que a interface mostra, rode `python3 scripts/locales.py` da raiz do repositório. Detalhes completos: [CONTRIBUTING.md](../CONTRIBUTING.md).

## Para agentes de IA e scripts

O VidPilot é feito para ser comandado por agentes: um servidor MCP embutido (`concat --mcp` — uma linha para configurar, [docs/MCP.md](MCP.md)), a mesma API servida como JSON-RPC, e o `concat-cli` move o motor sem interface. `AGENTS.md` na raiz do repositório é o contexto vinculante para qualquer agente que trabalhe neste repositório.

## Créditos e licença

- VidPilot é software livre sob **[AGPL-3.0-or-later](../LICENSE)**.
- Ele é construído sobre o **[Concat](https://github.com/jub0t/Concat)**, o editor de vídeo livre e de código aberto de [jub0t](https://github.com/jub0t) — o VidPilot é um fork dele, distribuído com nome e marca próprios (veja [TRADEMARK.md](../TRADEMARK.md)). O nome Concat e seu logotipo pertencem ao projeto Concat.
- O nome e a marca VidPilot são deste projeto: um triângulo de reprodução voando sobre um chevron de piloto, em `assets/brand/vidpilot-mark.svg`.
