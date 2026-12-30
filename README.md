# Monitor de sistema

<p align="center"><img alt="Logo do Monitor de sistema" src="assets/icon.png" width="112"></p>

Aplicativo nativo de monitoramento para Windows, escrito em Rust. A interface é exclusivamente em português brasileiro e não usa Tauri, navegador incorporado ou WebView. O crate que gera o novo programa fica em `native/`.

## Recursos

- Visão geral de CPU, memória, GPU e histórico de utilização.
- Uso por processador lógico, processos ordenados por CPU e classificação em grupos; caminho executável disponível ao passar o ponteiro sobre o nome.
- Uso de GPU, VRAM por adaptador e processo, temperatura, potência, clocks, ventilador e mecanismos gráficos quando o driver e o hardware disponibilizam essas informações.
- Temperaturas das zonas ACPI expostas pelo firmware e dos sensores de GPU compatíveis, mostradas no painel principal e no mini monitor.
- Janela secundária de mini monitor, ícone e menu da bandeja do Windows.
- Inventário local de hardware e histórico de energia, custo configurável e exportação de CSV em formato compatível com pt-BR.
- Configuração, categorias e histórico armazenados no próprio computador.

O monitor não encerra processos. Não instala driver de kernel nem solicita elevação de privilégios. A leitura complementar do inventário do Windows ocorre localmente quando solicitada pelo usuário.

## Compatibilidade e limitações

O alvo do instalador é Windows 11 x64 em processadores Intel ou AMD. As APIs padrão do Windows fornecem CPU, memória e processos. A temperatura é consultada localmente via WMI/ACPI e pelos sensores NVIDIA compatíveis; a disponibilidade e a interpretação das zonas ACPI dependem do firmware e podem não representar a temperatura do núcleo da CPU. A potência da CPU e de outros componentes é estimada; a potência, temperatura, clock e ventilador da GPU dependem dos sensores e do driver instalado. As estimativas de energia não substituem um medidor de tomada.

Os arquivos da interface React/Tauri antiga permanecem no repositório como referência de investigação. Eles não são usados para compilar a versão nativa. O workflow do Windows constrói exclusivamente `native/`.

## Privacidade e armazenamento

A versão nativa não inclui telemetria, conta, verificação automática de atualizações nem comunicação de runtime com servidores. A amostragem e o processamento são locais. O build naturalmente baixa dependências do Cargo; isso acontece durante a compilação, não como envio de dados do aplicativo em execução.

No Windows, configurações, categorias e histórico ficam em `%APPDATA%\com.kromaverso.monitor-de-sistema`. A nova versão reutiliza essa pasta para preservar os dados existentes que tenham formato compatível. O instalador instala somente em `%LOCALAPPDATA%\Programs\Monitor de sistema`; sua desinstalação não apaga a pasta de dados do usuário.

## Compilar e testar

Com Rust estável instalado:

```powershell
cargo fmt --manifest-path native/Cargo.toml -- --check
cargo test --manifest-path native/Cargo.toml --locked
cargo clippy --manifest-path native/Cargo.toml --locked --all-targets -- -D warnings
cargo run --manifest-path native/Cargo.toml --release
```

Para gerar o executável Windows x64 em um ambiente Windows com as ferramentas de build MSVC:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --manifest-path native/Cargo.toml --release --locked --target x86_64-pc-windows-msvc
```

Para criar o instalador manualmente, instale o Inno Setup 6.5 ou mais recente, compile o alvo MSVC acima e execute:

```powershell
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" /DAppVersion=0.2.0 native/installer/MonitorDeSistema.iss
```

O instalador aparece em `native/dist/`. Ele é por usuário, em português brasileiro e não solicita privilégios de administrador. O logo aprovado é usado no executável, na bandeja e no assistente de instalação.

## CI e download

O workflow [Windows installer](.github/workflows/windows-installer.yml) testa o código, compila para `x86_64-pc-windows-msvc`, cria o instalador Inno Setup e publica o `.exe` e seu SHA-256 como artefatos da execução do GitHub Actions. O artefato permanece sujeito ao prazo de retenção do Actions.

O instalador não é assinado por Authenticode. O SHA-256 serve para conferir integridade e não substitui assinatura, análise de segurança ou revisão do código-fonte. Confira o repositório e a execução do workflow antes de instalar; o hash do novo binário não foi enviado a serviços externos de análise.

## Estrutura

- `native/`: aplicativo nativo, coleta, estado, recursos e script Inno Setup.
- `src-tauri/src/categories.rs`, `energy.rs`, `gpu.rs` e `specs.rs`: módulos locais compartilhados, sem dependência de Tauri na compilação nativa.
- `src/` e os demais arquivos Tauri: implementação antiga mantida para investigação; não fazem parte do novo executável.
