# Guia de testes para QA

Como testar a Olaria no Linux e no macOS e como relatar o que encontrar.

## O que funciona em cada sistema

| Recurso | Linux (Wayland) | macOS (Apple Silicon) |
|---|---|---|
| Instalação | `.deb` | Compilar do código |
| Interface, editor, busca, temas | Sim | Sim |
| Inteligência de C#, compilar, NuGet, testes | Sim | Sim |
| Git com servidor (clonar, buscar, receber, enviar) | Sim | Sim |
| Depurar com F5, anexar a processo, diagnóstico | Sim | Sim |
| Terminal da Olaria | Sim | Sim |
| Terminal do sistema ("Executar em") | Sim | Ainda não |
| Guardar senhas no chaveiro | `secret-tool` | Ainda não |
| Excluir para a Lixeira | Sim | Ainda não: vai para `~/.local/share/Trash` |
| Abrir pasta no gerenciador de arquivos | Sim | Ainda não |
| Depurar em contêiner | Sim | Ainda não |
| Atalhos | `Ctrl`, como no Visual Studio | Os mesmos com `Ctrl`; os simples também com `Cmd` (`Cmd+S`) |

"Ainda não" é conhecido: não precisa de issue nova. macOS em Intel não é testado.

## Preparar

Use sempre um projeto de teste, nunca um repositório que você não possa perder.

### Linux

Ubuntu 24.04, Debian 13 ou mais novo, em sessão Wayland (`echo $XDG_SESSION_TYPE`) e com o
[.NET SDK 10](https://learn.microsoft.com/dotnet/core/install/linux).

- Versão publicada: baixe o `.deb` em
  [Releases](https://github.com/ThiagoNascBarros/olaria/releases/latest) e rode
  `sudo apt install ./olaria_*_amd64.deb`.
- Uma branch: siga "Como compilar" no [README](../README.pt-BR.md).

### macOS

Mac com chip M, Xcode ou `xcode-select --install`, [Rust](https://rustup.rs) e o
[.NET SDK 10](https://learn.microsoft.com/dotnet/core/install/macos).

```bash
git clone https://github.com/ThiagoNascBarros/olaria.git
cd olaria
cargo run --release
```

### Testar um pull request

```bash
git fetch origin pull/<número>/head:pr-<número>
git switch pr-<número>
cargo run --release
```

### Começar do zero

Feche a Olaria e renomeie `~/.config/olaria`, `~/.local/state/olaria` e `~/.local/share/olaria`,
no Linux e no macOS. Renomeie de volta para recuperar suas preferências.

## Roteiro

Faça nos dois sistemas e anote passou, falhou ou não testado. No macOS, as teclas F podem
precisar de `Fn`.

| # | Passo | Esperado |
|---|---|---|
| 1 | Abrir a Olaria e trocar o tema | Tela inicial sem erro, cores mudam na hora |
| 2 | Criar um aplicativo de console | Solução aberta com `Program.cs` |
| 3 | Digitar `Console.` | Lista de sugestões. Na primeira vez, baixa o servidor de C# |
| 4 | Apagar um `;` | Erro sublinhado e na Lista de Erros |
| 5 | `Ctrl+S`, fechar e reabrir | O texto continua lá |
| 6 | `Ctrl+Shift+B` | A Saída termina com "1 com êxito, 0 com falha" |
| 7 | `Ctrl+F5` | O programa roda no terminal |
| 8 | `F9` em uma linha e `F5` | Para na linha. Na primeira vez, baixa o depurador |
| 9 | `F10`, `F11` e passar o mouse numa variável | Avança e mostra o valor |
| 10 | `Shift+F5` | O programa termina |
| 11 | Criar um projeto xUnit e executar os testes | Resultado de cada teste |
| 12 | Instalar um pacote NuGet | Aparece em Dependências |
| 13 | Clonar um repositório público | Progresso e solução aberta |
| 14 | Alterar, fazer commit, enviar e receber | Histórico atualizado, sem travar |
| 15 | Renomear e excluir um arquivo na árvore | Muda no disco; o excluído vai para a lixeira |
| 16 | Depurar › Anexar ao Processo | O programa .NET em execução aparece na lista |
| 17 | Usar por 15 minutos | Digitação e rolagem sem engasgos |

### Testes automáticos

```bash
cargo test --workspace
cargo test --workspace -- --include-ignored
```

O segundo comando também roda os que usam o .NET SDK, o Docker e a internet. No macOS, acrescente
`--skip in_a_container`.

## Abrir uma issue

1. Procure nas [issues](https://github.com/ThiagoNascBarros/olaria/issues?q=is%3Aissue), abertas e
   fechadas. Se já existir, comente com o seu sistema.
2. Repita o problema do zero, com o menor projeto possível.
3. Abra uma [issue nova](https://github.com/ThiagoNascBarros/olaria/issues/new/choose) com o
   modelo "Problema". Um problema por issue.
4. No título, diga o sistema, a área e o que acontece: `[macOS] Git: receber não termina`.
5. Antes de anexar prints e logs, apague senhas, tokens e dados pessoais.

Dados que o modelo pede:

| | Linux | macOS |
|---|---|---|
| Versão da Olaria | `olaria --version` | `target/release/olaria --version` |
| Commit, se compilou | `git rev-parse --short HEAD` | `git rev-parse --short HEAD` |
| Sistema | `cat /etc/os-release` | `sw_vers` |
| Processador | `uname -m` | `uname -m` |
| .NET | `dotnet --version` | `dotnet --version` |

Os logs do servidor de C# ficam em `~/.local/state/olaria/logs`.

| Gravidade | Quando usar |
|---|---|
| Crítica | Fecha sozinha, perde dados ou não abre |
| Alta | Um recurso principal não funciona e não há outro caminho |
| Média | Falha, mas dá para contornar |
| Baixa | Texto, alinhamento ou aparência |

Falha de segurança não vai em issue pública: siga o [SECURITY.md](../SECURITY.md).
