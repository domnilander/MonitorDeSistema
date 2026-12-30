<p align="center">
  <img alt="Monitor de sistema" src="assets/icon.png" width="112">
</p>

<h1 align="center">Monitor de sistema</h1>

<p align="center">
  <b>Monitor de sistema leve e bonito para Windows: CPU, GPU, memória e os apps por trás delas.</b><br>
  Os processos ficam agrupados pelo que são: todo o Unreal Engine aparece numa linha só, com o total.<br>
  Fica na bandeja, tem um mini monitor a um clique e mostra quanto o PC gasta de energia.
</p>

<p align="center">
  <a href="README.md">English</a>
</p>

<p align="center">
  <img alt="Visão geral do Monitor de sistema" src="docs/images/overview.png" width="860">
</p>

## O que ele faz

- **Processos agrupados por categoria:** Unreal Engine, navegadores, jogos, desenvolvimento, design e mais, com o total de CPU, GPU, memória e VRAM de cada grupo. As regras são editáveis, e dá para mover um app de categoria com o botão direito.
- **Widget para desktop:** o mini monitor abre pela bandeja, pode ser fixado sobre as janelas e arrastado pela tela.
- **Windows 11 x64 Intel e AMD:** uso da CPU, memória, processos e frequências por APIs padrão do Windows; métricas da GPU incluem uso e, quando disponíveis no driver, sensores NVIDIA.
- **Consumo e custo:** registra a energia do PC hora a hora e calcula o custo com a tarifa da sua distribuidora (vem com a da Enel SP), dividido por categoria. Exporta para planilha.
- **Meu PC:** todo o hardware, com um botão para compartilhar as specs como texto ou imagem, sem nome do PC, rede ou números de série.
- **3 idiomas:** português, inglês e espanhol, seguindo o idioma do Windows ou o escolhido em Ajustes.

## Instalar

Este repositório ainda não publica um instalador assinado. A configuração gera um instalador NSIS por usuário para Windows 11 x64 (Intel/AMD), sem solicitar elevação. Depois de executar o workflow `Windows installer`, baixe o artefato `monitor-de-sistema-windows-x64-nsis` na execução do GitHub Actions. Compare o arquivo `.sha256` incluído com o instalador para detectar corrupção acidental; hash não é assinatura digital, então confira também o código-fonte e a execução do Actions antes de abrir o arquivo.

Se estiver substituindo uma instalação anterior que usava uma tarefa agendada elevada, desinstale-a em Configurações do Windows → Aplicativos e confira o Agendador de Tarefas para remover qualquer tarefa remanescente (pode exigir aprovação de administrador). O instalador por usuário não altera silenciosamente tarefas elevadas preexistentes.

## Como rodar o código

Windows 11 x64 com [Rust](https://rustup.rs/), [Node.js](https://nodejs.org/) 20+ e o WebView2:

```bash
git clone https://github.com/domnilander/MonitorDeSistema.git
cd MonitorDeSistema
npm install
npm run tauri dev      # roda o app
npm run tauri build    # gera o instalador em src-tauri/target/release/bundle/nsis
```

## Temperatura da CPU

Por segurança, esta versão não instala drivers de kernel nem executa o aplicativo como administrador. O monitor de CPU, núcleos, frequência, memória e processos funciona em Intel e AMD x64 usando APIs padrão do Windows. A temperatura e a potência medidas da CPU não são coletadas nesta versão; qualquer estimativa de energia é identificada como estimativa. Sensores de GPU dependem do suporte do driver correspondente.

## Onde ficam os dados

Tudo fica no seu PC, em `%APPDATA%\com.kromaverso.monitor-de-sistema`: configurações, categorias, specs e o histórico de energia (`energy.json`, hora a hora, cerca de 1 MB por ano). O aplicativo não envia esses dados para servidores externos.
Como o identificador do aplicativo mudou, ele passa a usar uma nova pasta de configurações; dados de instalações anteriores permanecem na pasta antiga e não são migrados automaticamente.

Os detalhes técnicos (como a energia é dividida e a estrutura do código) estão no [README em inglês](README.md).

---

<p align="center">
  <sub>Feito pela <a href="https://github.com/Kromaverso">Kromaverso</a>.</sub>
</p>
