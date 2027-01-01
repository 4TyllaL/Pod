# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/); versões seguem [SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

### Adicionado
- **Tema NT** (opcional, em **Ajustes** no menu da bandeja): vidro com desfoque real do que está atrás do cartão, discos coloridos, luz na borda e números fortes, para combinar com o Dockn't e o Notchn't. Vale para todos os widgets e notas; o visual padrão não muda. Sem suporte no Windows, ou com os efeitos de transparência desligados, o cartão fica quase opaco.
- **Tema Pontos** (opcional, em **Ajustes** no menu da bandeja): numerais, ícones, anéis e trilhas desenhados em pontos, cartões redondos e em pílula, em preto, branco e o laranja da NTStudio. Vale para Clima, Relógio, Calendário, Bateria, Água e Música; os demais widgets e o visual padrão não mudam.

## [1.0.0] - 2026-10-21

Primeira versão pública.

### Adicionado
- Widgets de desktop nativos (Rust, Direct2D/DirectComposition, sem Electron nem WebView): cerca de 40 tipos de cartão, mais notas de texto, na camada da área de trabalho (sempre atrás dos aplicativos, sem roubar o foco).
- Visual estilo macOS: cartões com material liso, anéis concêntricos (Sistema), previsão por hora, calendário com próximo evento, progresso do ano em 12 segmentos, capa de música tingindo o cartão; temas claro, escuro e alto contraste; vidro translúcido opcional.
- Menu da bandeja próprio (cantos arredondados, ícones, submenus) com **Ajustes**: iniciar com o Windows, modo desempenho (esconde os cartões sob apps em tela cheia), vidro e widgets de internet.
- Modo de edição com galeria na base da tela (categorias, clicar ou arrastar para adicionar), selos de remover, espaços "+" tracejados para escolher o lugar e "Restaurar padrão" com confirmação.
- Primeira execução com 3 widgets (Relógio, Calendário, Sistema).
- Persistência atômica com geração anterior e recuperação; widgets de internet desligados por padrão (opt-in), sem telemetria.
- Pacote reproduzível (`tools/package.ps1`): ZIP com `Pod.exe`, instalador/desinstalador PowerShell, licenças de terceiros e checksums.

### Limitações conhecidas
- Acessibilidade não validada (Narrator, foco de teclado nos cartões, IME).
- Testado só em Windows 11; pacote sem assinatura digital.

[1.0.0]: https://github.com/4TyllaL/Pod/releases/tag/v1.0.0
