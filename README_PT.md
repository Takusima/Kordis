# Kordis

**Kordis** é um cliente desktop não oficial para Discord, desenvolvido em **Rust** e **Slint**.

Este repositório dá continuidade à base MIT do [Litecord](https://github.com/Ak4ai/Litecord). A origem do código e as alterações específicas do Kordis estão documentadas em [Code Provenance](docs/CODE_PROVENANCE.md). O Kordis não é afiliado nem endossado pelo Discord.

[![CI](https://github.com/Takusima/Kordis/actions/workflows/ci.yml/badge.svg)](https://github.com/Takusima/Kordis/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2021-orange)](https://www.rust-lang.org/)
[![Slint](https://img.shields.io/badge/UI-Slint-blue)](https://slint.dev/)
[![License](https://img.shields.io/badge/License-MIT-green)](LICENSE)

<p align="center">
  <img src="assets/demo_preview.gif" alt="Prévia da interface do Kordis" width="720">
</p>

## Status do projeto

- **Versão:** 1.4.0-beta
- **Plataforma principal:** Windows 10 x64
- **Etapa:** beta / desenvolvimento ativo
- **Versões pré-compiladas:** ainda não publicadas

O Windows é atualmente o principal alvo de desenvolvimento e validação. Linux e macOS devem ser considerados não validados até que builds e testes específicos sejam concluídos.

## Recursos principais

- Canais de texto, mensagens diretas e anexos.
- Canais de voz e comunicação por áudio.
- Compartilhamento de tela com suporte a codificação por hardware quando disponível. Esse recurso ainda está sendo validado em diferentes hardwares e redes.
- Aparência personalizável, incluindo temas e imagem de perfil local.
- Armazenamento local de sessões com proteção específica para cada sistema operacional.

Alguns recursos podem estar incompletos ou variar conforme os serviços do Discord, sistema operacional, GPU, drivers e rede.

## Uso de recursos: observações iniciais

Os números abaixo são observações preliminares informadas pelo usuário, não resultados de benchmarks controlados.

| Métrica | Kordis | Discord desktop |
| :--- | :--- | :--- |
| CPU ao navegar no chat | Cerca de **9%** normalmente; picos de até **21%** observados | Não medido nas mesmas condições |
| RAM | Cerca de **112 MB** observados | Não medido nas mesmas condições |

A máquina de teste, versões dos aplicativos, ambiente de execução, perfil de energia e processos em segundo plano ainda não foram registrados. Portanto, esses valores não representam uma comparação direta. É necessário medir os dois aplicativos na mesma máquina e nas mesmas condições.

Os scripts e instruções de medição estão em [scripts/perf](scripts/perf/README.md).

## Compilar do código-fonte

### Requisitos

- Windows 10 x64.
- Rust stable com o alvo `x86_64-pc-windows-msvc`.
- Visual Studio 2022 Build Tools com ferramentas de compilação C++ (MSVC).

### Compilação

```powershell
git clone https://github.com/Takusima/Kordis.git
cd Kordis
cargo build --release --bin kordis
```

O executável será criado em `target/release/kordis.exe`.

Para executar em modo de desenvolvimento:

```powershell
cargo run --bin kordis
```

## Estrutura do repositório

| Caminho | Finalidade |
| :--- | :--- |
| `src/` | Lógica da aplicação em Rust |
| `ui/` | Definições da interface Slint |
| `assets/` | Ícones e mídia |
| `docs/` | Notas técnicas, auditorias e proveniência |
| `scripts/perf/` | Scripts de desempenho e testes ponta a ponta |

## Contribuir

Mantenha as alterações focadas e fáceis de revisar. Antes de enviar uma contribuição, execute:

```powershell
cargo fmt --check
cargo check --bin kordis
cargo test --bin kordis
```

Descreva as mudanças e os testes realizados. Evite refatorações sem relação com a correção solicitada.

## Créditos e licença

O Kordis mantém os créditos ao projeto original [Litecord](https://github.com/Ak4ai/Litecord). A licença MIT está em [LICENSE](LICENSE). Componentes vendorizados e dependências de terceiros podem ter termos próprios; consulte [Code Provenance](docs/CODE_PROVENANCE.md) antes de redistribuir.
