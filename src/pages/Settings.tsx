import { LuFolderOpen, LuLanguages, LuMonitor } from "react-icons/lu";
import { api } from "../api";
import { Segmented, Toggle } from "../components/ui";
import { LANGS, t } from "../i18n";
import type { Monitor } from "../App";

export default function Settings({ m }: { m: Monitor }) {
  const s = m.settings;
  if (!s) return null;
  const set = (p: Partial<typeof s>) => m.setSettings({ ...s, ...p });
  return (
    <div className="page" style={{ maxWidth: 760 }}>
      <div className="page-head"><div className="grow"><h1>{t("Ajustes")}</h1></div></div>

      <div className="section-title">{t("Geral")}</div>
      <div className="list">
        <div className="list-row">
          <div className="t"><b><LuLanguages size={14} style={{ verticalAlign: -2 }} /> {t("Idioma")}</b><small>{t("Automático segue o idioma do Windows.")}</small></div>
          <Segmented value={s.language || "auto"} onChange={(v) => set({ language: v })} options={LANGS.map(([id, name]) => [id, id === "auto" ? t(name) : name] as [string, string])} />
        </div>
        <div className="list-row">
          <div className="t"><b>{t("Iniciar com o Windows")}</b><small>{t("Abre direto na bandeja, sem mostrar a janela.")}</small></div>
          <Toggle on={m.autostart} onChange={m.setAutostart} label={t("Iniciar com o Windows")} />
        </div>
        <div className="list-row">
          <div className="t"><b>{t("Frequência de atualização")}</b><small>{t("Com todas as janelas fechadas o kMonitor lê só o essencial, a cada 2 s.")}</small></div>
          <Segmented value={String(s.intervalMs)} onChange={(v) => set({ intervalMs: Number(v) })} options={[["500", t("0,5 s")], ["1000", "1 s"], ["2000", "2 s"]]} />
        </div>
      </div>

      <div className="section-title">{t("Widget do desktop")}</div>
      <div className="list">
        <div className="list-row">
          <div className="t"><b><LuMonitor size={14} style={{ verticalAlign: -2 }} /> {t("Mini monitor flutuante")}</b><small>{t("Abra o widget agora; use o pino para mantê-lo visível e arraste-o pela tela.")}</small></div>
          <button className="btn primary" onClick={() => api.showMini()}>{t("Abrir widget")}</button>
        </div>
      </div>

      <div className="section-title">{t("Bandeja e mini monitor")}</div>
      <div className="list">
        <div className="list-row">
          <div className="t"><b>{t("Ícone da bandeja")}</b><small>{t("Clique no ícone para abrir o mini monitor; clique duplo abre o app inteiro.")}</small></div>
          <Segmented value={s.trayStyle} onChange={(v) => set({ trayStyle: v })} options={[["bars", t("Barras CPU+GPU")], ["cpu", "% CPU"], ["gpu", "% GPU"]]} />
        </div>
        <div className="list-row">
          <div className="t"><b>{t("Fixar mini monitor na tela")}</b><small>{t("Vira um widget flutuante que você arrasta para onde quiser e não some ao clicar fora.")}</small></div>
          <Toggle on={s.miniPinned} onChange={(v) => set({ miniPinned: v })} label={t("Fixar mini monitor na tela")} />
        </div>
      </div>

      <div className="section-title">{t("Registro e integrações")}</div>
      <div className="list">
        <div className="list-row">
          <div className="t"><b>{t("Gravar CSV")}</b><small>{t("Um arquivo por sessão em Documentos\\kMonitor com CPU, GPU, RAM, clocks e sensores disponíveis.")}</small></div>
          <button className="btn ghost" onClick={() => api.openLogs()}><LuFolderOpen size={14} /> {t("Abrir pasta")}</button>
          <Toggle on={s.logCsv} onChange={(v) => set({ logCsv: v })} label={t("Gravar CSV")} />
        </div>
        <div className="list-row">
          <div className="t">
            <b>Stream Deck</b>
            <small>{t("Libera os dados para o plugin kMonitor do Stream Deck em http://127.0.0.1:{port}/v1/stats. Só este PC acessa.", { port: m.apiPort })}</small>
          </div>
          <Toggle on={s.apiEnabled} onChange={(v) => set({ apiEnabled: v })} label="Stream Deck" />
        </div>
      </div>

      <div className="list" style={{ marginTop: 8 }}>
        <div className="list-row">
          <div className="t"><b>{t("Sair do kMonitor")}</b><small>{t("Fechar a janela só esconde o app na bandeja. Isto encerra de vez.")}</small></div>
          <button className="btn danger" onClick={() => api.quit()}>{t("Sair")}</button>
        </div>
      </div>
    </div>
  );
}
