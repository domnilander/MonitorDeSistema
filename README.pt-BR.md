<p align="center">
  <img alt="kMonitor" src="assets/icon.png" width="112">
</p>

<h1 align="center">kMonitor</h1>

<p align="center">
  <b>Monitor de sistema leve e bonito para Windows: CPU, GPU, memória e os apps por trás delas.</b><br>
  Os processos ficam agrupados pelo que são: todo o Unreal Engine aparece numa linha só, com o total.<br>
  Fica na bandeja, tem um mini monitor a um clique e mostra quanto o PC gasta de energia.
</p>

<p align="center">
  <a href="README.md">English</a>
</p>

<p align="center">
  <img alt="Visão geral do kMonitor" src="docs/images/overview.png" width="860">
</p>

## O que ele faz

- **Processos agrupados por categoria:** Unreal Engine, navegadores, jogos, desenvolvimento, design e mais, com o total de CPU, GPU, memória e VRAM de cada grupo. As regras são editáveis, e dá para mover um app de categoria com o botão direito.
- **Widget para desktop:** o mini monitor abre pela bandeja, pode ser fixado sobre as janelas e arrastado pela tela.
- **Windows 11 x64 Intel e AMD:** uso da CPU, memória, processos e frequências por APIs padrão do Windows; métricas da GPU incluem uso e, quando disponíveis no driver, sensores NVIDIA.
- **Consumo e custo:** registra a energia do PC hora a hora e calcula o custo com a tarifa da sua distribuidora (vem com a da Enel SP), dividido por categoria. Exporta para planilha.
- **Meu PC:** todo o hardware, com um botão para compartilhar as specs como texto ou imagem, sem nome do PC, rede ou números de série.
- **Stream Deck:** plugin com gauges de uso, temperatura e consumo nas teclas.
- **3 idiomas:** português, inglês e espanhol, seguindo o idioma do Windows ou o escolhido em Ajustes.

## Instalar

Este repositório ainda não publica um instalador assinado. A configuração gera um instalador NSIS por usuário para Windows 11 x64 (Intel/AMD), sem solicitar elevação. Depois de executar o workflow `Windows installer`, baixe o artefato `kMonitor-windows-x64-nsis` na execução do GitHub Actions. Compare o arquivo `.sha256` incluído com o instalador para detectar corrupção acidental; hash não é assinatura digital, então confira também o código-fonte e a execução do Actions antes de abrir o arquivo.

Ao atualizar de uma versão antiga do kMonitor que usava tarefa agendada elevada, desinstale-a em Configurações do Windows → Aplicativos e depois confira o Agendador de Tarefas; remova a tarefa `kMonitor` se ainda existir (pode exigir aprovação de administrador). O novo instalador por usuário não altera silenciosamente uma tarefa elevada já registrada.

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

Tudo fica no seu PC, em `%APPDATA%\com.kromaverso.kmonitor`: configurações, categorias, specs e o histórico de energia (`energy.json`, hora a hora, cerca de 1 MB por ano). Nada é enviado para a internet. A API local do Stream Deck fica desativada por padrão; ao ativá-la, ela escuta apenas em `127.0.0.1`.

Os detalhes técnicos (como a energia é dividida, a API local, a estrutura do código) estão no [README em inglês](README.md).

---

<p align="center">
  <sub>Feito pela <a href="https://github.com/Kromaverso">Kromaverso</a>.</sub>
</p>
