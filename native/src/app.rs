use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(windows)]
use std::sync::mpsc;
#[cfg(windows)]
use std::sync::mpsc::Receiver;
#[cfg(windows)]
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{
    self, Align, Color32, Context, Layout, Pos2, RichText, ScrollArea, Sense, Shape, Stroke, Ui,
    Vec2, ViewportBuilder, ViewportCommand,
};
use eframe::{CreationContext, Frame};

use crate::collector::{HistPoint, Snapshot};
use crate::energy::BASE;
use crate::settings::Shared;
use crate::thermal::ThermalSensor;

const BG: Color32 = Color32::from_rgb(12, 17, 27);
const PANEL: Color32 = Color32::from_rgb(20, 27, 40);
const PANEL_ALT: Color32 = Color32::from_rgb(25, 34, 49);
const TEXT: Color32 = Color32::from_rgb(234, 241, 250);
const MUTED: Color32 = Color32::from_rgb(145, 160, 181);
const BLUE: Color32 = Color32::from_rgb(69, 178, 255);
const GREEN: Color32 = Color32::from_rgb(72, 211, 133);
const PURPLE: Color32 = Color32::from_rgb(177, 130, 255);
const ORANGE: Color32 = Color32::from_rgb(255, 174, 85);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Overview,
    Processes,
    Energy,
    Hardware,
    Settings,
}

#[cfg(windows)]
#[derive(Clone, Copy)]
enum TrayAction {
    Open,
    Mini,
    Exit,
}

pub struct NativeApp {
    shared: Arc<Shared>,
    page: Page,
    logo: Option<egui::TextureHandle>,
    #[cfg(windows)]
    receiver: Receiver<TrayAction>,
    mini_open: Arc<AtomicBool>,
    exit_requested: bool,
    #[cfg(windows)]
    tray_icon: Option<tray_icon::TrayIcon>,
    #[cfg(windows)]
    tray_ready: bool,
    status_message: String,
}

impl NativeApp {
    pub fn new(cc: &CreationContext<'_>, shared: Arc<Shared>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = PANEL;
        visuals.override_text_color = Some(TEXT);
        visuals.widgets.noninteractive.bg_fill = PANEL;
        visuals.widgets.inactive.bg_fill = PANEL_ALT;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(37, 51, 71);
        visuals.widgets.active.bg_fill = Color32::from_rgb(42, 104, 153);
        cc.egui_ctx.set_visuals(visuals);

        let logo = image::load_from_memory(include_bytes!("../assets/logo.png"))
            .ok()
            .map(|image| {
                let image = image.thumbnail(144, 144).to_rgba8();
                let (width, height) = image.dimensions();
                cc.egui_ctx.load_texture(
                    "marca-monitor-de-sistema",
                    egui::ColorImage::from_rgba_unmultiplied(
                        [width as usize, height as usize],
                        image.as_raw(),
                    ),
                    egui::TextureOptions::LINEAR,
                )
            });

        #[cfg(windows)]
        let (sender, receiver) = mpsc::channel();
        #[cfg(windows)]
        let (tray_icon, tray_ready) = create_tray(&cc.egui_ctx, sender.clone());

        Self {
            shared,
            page: Page::Overview,
            logo,
            #[cfg(windows)]
            receiver,
            mini_open: Arc::new(AtomicBool::new(false)),
            exit_requested: false,
            #[cfg(windows)]
            tray_icon,
            #[cfg(windows)]
            tray_ready,
            status_message: String::new(),
        }
    }

    #[cfg(windows)]
    fn handle_actions(&mut self, ctx: &Context) {
        while let Ok(action) = self.receiver.try_recv() {
            match action {
                TrayAction::Open => {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                TrayAction::Mini => {
                    self.mini_open.store(true, Ordering::Relaxed);
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                TrayAction::Exit => {
                    self.exit_requested = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }

    fn navigation(&mut self, ui: &mut Ui, snapshot: &Snapshot) {
        egui::Frame::new()
            .fill(Color32::from_rgb(15, 21, 32))
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(logo) = &self.logo {
                        ui.add(egui::Image::new((logo.id(), Vec2::splat(38.0))));
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Monitor de sistema")
                                .strong()
                                .size(15.0)
                                .color(TEXT),
                        );
                        ui.label(RichText::new("Monitoramento local").size(10.0).color(MUTED));
                    });
                    ui.add_space(16.0);
                    self.nav_item(ui, Page::Overview, "◉", "Visão geral");
                    self.nav_item(ui, Page::Processes, "▤", "Processos");
                    self.nav_item(ui, Page::Energy, "ϟ", "Energia");
                    self.nav_item(ui, Page::Hardware, "▦", "Meu PC");
                    self.nav_item(ui, Page::Settings, "⚙", "Ajustes");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("▣  Mini monitor").clicked() {
                            self.mini_open.store(true, Ordering::Relaxed);
                        }
                        let ram = percent(snapshot.memory.used, snapshot.memory.total);
                        ui.label(
                            RichText::new(format!(
                                "RAM {ram:.0}%  ·  CPU {:.0}%",
                                snapshot.cpu.usage
                            ))
                            .size(10.0)
                            .color(MUTED),
                        );
                    });
                });
            });
        ui.add_space(16.0);
    }

    fn nav_item(&mut self, ui: &mut Ui, page: Page, icon: &str, title: &str) {
        let selected = self.page == page;
        let fill = if selected {
            Color32::from_rgb(31, 62, 87)
        } else {
            Color32::TRANSPARENT
        };
        let text_color = if selected { BLUE } else { MUTED };
        let button = egui::Button::new(
            RichText::new(format!("{icon}   {title}"))
                .size(14.0)
                .color(text_color),
        )
        .fill(fill)
        .corner_radius(9.0)
        .min_size(Vec2::new(118.0, 36.0));
        if ui.add(button).clicked() {
            self.page = page;
        }
    }

    fn content(&mut self, ui: &mut Ui, snapshot: &Snapshot, history: &[HistPoint]) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                let (title, subtitle) = match self.page {
                    Page::Overview => (
                        "Visão geral",
                        "Acompanhe o uso do seu computador em tempo real.",
                    ),
                    Page::Processes => (
                        "Processos",
                        "Veja os aplicativos que mais usam os recursos do PC.",
                    ),
                    Page::Energy => ("Energia", "Estimativas locais de consumo e custo."),
                    Page::Hardware => ("Meu PC", "Resumo do hardware detectado neste computador."),
                    Page::Settings => ("Ajustes", "Configure intervalos e estimativas de energia."),
                };
                ui.heading(RichText::new(title).size(25.0).strong().color(TEXT));
                ui.label(RichText::new(subtitle).size(13.0).color(MUTED));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                #[cfg(windows)]
                if !self.tray_ready {
                    ui.label(
                        RichText::new("Bandeja indisponível")
                            .size(11.0)
                            .color(ORANGE),
                    );
                }
                let updated = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(
                    snapshot.timestamp as i64,
                )
                .map(|value| {
                    value
                        .with_timezone(&chrono::Local)
                        .format("%H:%M:%S")
                        .to_string()
                })
                .unwrap_or_else(|| "--:--:--".into());
                ui.label(
                    RichText::new(format!("Atualizado às {updated}"))
                        .size(10.0)
                        .color(MUTED),
                );
                ui.label(RichText::new("●  Coleta ativa").size(12.0).color(GREEN));
            });
        });
        ui.add_space(20.0);
        match self.page {
            Page::Overview => dashboard(ui, snapshot, history, &self.shared),
            Page::Processes => processes_page(ui, snapshot, &self.shared),
            Page::Energy => energy_page(ui, snapshot, &self.shared, &mut self.status_message),
            Page::Hardware => hardware_page(ui, snapshot, &self.shared),
            Page::Settings => settings_page(ui, &self.shared, &mut self.status_message),
        }
    }

    fn mini_viewport(&self, ctx: &Context) {
        let viewport_id = egui::ViewportId::from_hash_of("monitor-de-sistema-mini");
        if !self.mini_open.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd_to(viewport_id, ViewportCommand::Close);
            return;
        }
        let shared = Arc::clone(&self.shared);
        let mini_open = Arc::clone(&self.mini_open);
        let builder = ViewportBuilder::default()
            .with_title("Monitor de sistema · Mini monitor")
            .with_inner_size([340.0, 210.0])
            .with_min_inner_size([300.0, 180.0])
            .with_always_on_top()
            .with_taskbar(false);
        ctx.show_viewport_deferred(viewport_id, builder, move |ui, _class| {
            if ui.ctx().input(|input| input.viewport().close_requested()) {
                mini_open.store(false, Ordering::Relaxed);
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            ui.ctx().set_visuals(egui::Visuals::dark());
            let snapshot = shared.snapshot.read().clone();
            let thermal_sensors = shared.thermal_sensors.read().clone();
            egui::Frame::new()
                .fill(BG)
                .inner_margin(16.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Monitor de sistema")
                                .size(14.0)
                                .strong()
                                .color(TEXT),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("Fechar").clicked() {
                                mini_open.store(false, Ordering::Relaxed);
                                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                            }
                        });
                    });
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        mini_metric(ui, "CPU", snapshot.cpu.usage, BLUE);
                        mini_metric(
                            ui,
                            "RAM",
                            percent(snapshot.memory.used, snapshot.memory.total),
                            GREEN,
                        );
                        let gpu = snapshot
                            .gpus
                            .iter()
                            .map(|value| value.usage)
                            .fold(0.0_f32, f32::max);
                        mini_metric(ui, "GPU", gpu, PURPLE);
                    });
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("Consumo estimado na tomada")
                            .size(11.0)
                            .color(MUTED),
                    );
                    ui.label(
                        RichText::new(format!("{:.0} W", snapshot.power.wall))
                            .size(20.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.label(
                        RichText::new(temperature_summary(&thermal_sensors, &snapshot))
                            .size(10.0)
                            .color(MUTED),
                    );
                });
        });
    }
}

impl eframe::App for NativeApp {
    #[cfg(windows)]
    fn logic(&mut self, ctx: &Context, _frame: &mut Frame) {
        self.handle_actions(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let ctx = ui.ctx().clone();
        if self.exit_requested {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        if ctx.input(|input| input.viewport().close_requested()) {
            #[cfg(windows)]
            let can_hide = self.tray_ready;
            #[cfg(not(windows))]
            let can_hide = false;
            if can_hide {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                self.shared.detailed.store(false, Ordering::Relaxed);
                return;
            }
        }

        let snapshot = self.shared.snapshot.read().clone();
        let history = self
            .shared
            .history
            .read()
            .iter()
            .copied()
            .collect::<Vec<_>>();
        self.shared.detailed.store(true, Ordering::Relaxed);
        egui::Frame::new()
            .fill(BG)
            .inner_margin(egui::Margin::symmetric(20, 18))
            .show(ui, |root| {
                self.navigation(root, &snapshot);
                self.content(root, &snapshot, &history);
            });
        self.mini_viewport(&ctx);
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.shared.save_settings();
        self.shared.save_categories();
        self.shared.save_energy();
        #[cfg(windows)]
        {
            // Keep the native tray icon alive until the process exits.
            let _ = self.tray_icon.as_ref();
        }
    }
}

#[cfg(windows)]
fn create_tray(ctx: &Context, sender: Sender<TrayAction>) -> (Option<tray_icon::TrayIcon>, bool) {
    use std::sync::Arc as StdArc;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};

    let open = MenuItem::with_id("abrir", "Abrir Monitor de sistema", true, None);
    let mini = MenuItem::with_id("mini", "Abrir mini monitor", true, None);
    let exit = MenuItem::with_id("sair", "Sair", true, None);
    let open_id = open.id().clone();
    let mini_id = mini.id().clone();
    let exit_id = exit.id().clone();
    let menu = Menu::new();
    let _ = menu.append(&open);
    let _ = menu.append(&mini);
    let _ = menu.append(&exit);

    let image = image::load_from_memory(include_bytes!("../assets/logo-tray.png"));
    let Some(icon) = image.ok().and_then(|image| {
        let rgba = image.into_rgba8();
        let (width, height) = rgba.dimensions();
        Icon::from_rgba(rgba.into_raw(), width, height).ok()
    }) else {
        return (None, false);
    };

    let tray = TrayIconBuilder::new()
        .with_tooltip("Monitor de sistema")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(icon)
        .build();
    let Ok(tray) = tray else {
        return (None, false);
    };

    let tray_sender = sender.clone();
    let tray_ctx = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(
            event,
            TrayIconEvent::Click { .. } | TrayIconEvent::DoubleClick { .. }
        ) {
            let _ = tray_sender.send(TrayAction::Open);
            tray_ctx.request_repaint();
        }
    }));

    let menu_ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(StdArc::new(move |event| {
        let action = if event.id == open_id {
            Some(TrayAction::Open)
        } else if event.id == mini_id {
            Some(TrayAction::Mini)
        } else if event.id == exit_id {
            Some(TrayAction::Exit)
        } else {
            None
        };
        if let Some(action) = action {
            let _ = sender.send(action);
            menu_ctx.request_repaint();
        }
    })));
    (Some(tray), true)
}

fn dashboard(ui: &mut Ui, snapshot: &Snapshot, history: &[HistPoint], shared: &Arc<Shared>) {
    ui.columns(3, |columns| {
        metric_card(
            &mut columns[0],
            "PROCESSADOR",
            &format!("{:.0}%", snapshot.cpu.usage),
            &format!(
                "{} thread(s) · {} MHz",
                snapshot.cpu.threads, snapshot.cpu.mhz
            ),
            snapshot.cpu.usage,
            BLUE,
        );
        metric_card(
            &mut columns[1],
            "MEMÓRIA",
            &format!(
                "{:.0}%",
                percent(snapshot.memory.used, snapshot.memory.total)
            ),
            &format!(
                "{} / {}",
                format_bytes(snapshot.memory.used),
                format_bytes(snapshot.memory.total)
            ),
            percent(snapshot.memory.used, snapshot.memory.total),
            GREEN,
        );
        let gpu = snapshot.gpus.iter().max_by_key(|value| value.vram_total);
        let (value, subtitle, usage) = gpu
            .map(|g| {
                (
                    format!("{:.0}%", g.usage),
                    format!("{} · {} de VRAM", g.name, format_bytes(g.vram_used)),
                    g.usage,
                )
            })
            .unwrap_or_else(|| ("—".into(), "Sensor da GPU indisponível".into(), 0.0));
        metric_card(
            &mut columns[2],
            "PLACA DE VÍDEO",
            &value,
            &subtitle,
            usage,
            PURPLE,
        );
    });
    let thermal_sensors = shared.thermal_sensors.read().clone();
    temperature_panel(ui, snapshot, &thermal_sensors);
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Uso ao longo do tempo")
                    .size(16.0)
                    .strong()
                    .color(TEXT),
            );
            let seconds = history
                .last()
                .zip(history.first())
                .map(|(last, first)| last.timestamp.saturating_sub(first.timestamp) / 1000)
                .unwrap_or(0);
            ui.label(
                RichText::new(format!(
                    "CPU, memória e GPU · {} amostras · janela de {seconds} s",
                    history.len()
                ))
                .size(11.0)
                .color(MUTED),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            legend(ui, "CPU", BLUE);
            legend(ui, "Memória", GREEN);
            legend(ui, "GPU", PURPLE);
        });
    });
    ui.add_space(8.0);
    history_chart(ui, history);

    ui.add_space(16.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Aplicativos por uso")
                .size(16.0)
                .strong()
                .color(TEXT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new("Use a aba Processos para ver a lista completa")
                    .size(10.0)
                    .color(MUTED),
            );
        });
    });
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(12.0)
        .inner_margin(14.0)
        .show(ui, |ui| {
            if snapshot.groups.is_empty() {
                ui.label(RichText::new("Aguardando a primeira leitura de processos…").color(MUTED));
            } else {
                for group in snapshot.groups.iter().take(5) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(category_name(&group.id)).strong().color(TEXT));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} processo(s)", group.count)).color(MUTED),
                            );
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new(format!("RAM {}", format_bytes(group.memory)))
                                    .color(MUTED),
                            );
                            ui.add_space(12.0);
                            ui.label(RichText::new(format!("CPU {:.1}%", group.cpu)).color(BLUE));
                        });
                    });
                    ui.add_space(6.0);
                }
            }
        });
    ui.add_space(10.0);
    ui.label(
        RichText::new("Potência e consumo são estimativas; sensores de GPU dependem do driver.")
            .size(10.0)
            .color(MUTED),
    );
}

fn temperature_panel(ui: &mut Ui, snapshot: &Snapshot, sensors: &[ThermalSensor]) {
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(12.0)
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.label(
                RichText::new("Temperaturas disponíveis")
                    .size(14.0)
                    .strong()
                    .color(TEXT),
            );
            ui.add_space(6.0);
            let mut available = false;
            ui.horizontal_wrapped(|ui| {
                for sensor in sensors {
                    available = true;
                    ui.label(
                        RichText::new(format!("{}: {:.0} °C", sensor.label, sensor.celsius))
                            .color(BLUE),
                    );
                }
                for gpu in &snapshot.gpus {
                    if let Some(temperature) = gpu.temperature {
                        available = true;
                        ui.label(
                            RichText::new(format!("{}: {temperature} °C", gpu.name))
                                .color(PURPLE),
                        );
                    }
                }
            });
            if !available {
                ui.label(
                    RichText::new(
                        "O firmware ou o driver não disponibilizou sensores compatíveis.",
                    )
                    .color(MUTED),
                );
            }
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Zonas ACPI podem indicar uma região do sistema, não a temperatura do núcleo da CPU.",
                )
                .size(10.0)
                .color(MUTED),
            );
        });
}

fn temperature_summary(sensors: &[ThermalSensor], snapshot: &Snapshot) -> String {
    let mut readings = Vec::new();
    if let Some(sensor) = sensors.first() {
        readings.push(format!("ACPI {:.0} °C", sensor.celsius));
    }
    if let Some(temperature) = snapshot.gpus.iter().filter_map(|gpu| gpu.temperature).max() {
        readings.push(format!("GPU {temperature} °C"));
    }
    if readings.is_empty() {
        "Temperatura: indisponível neste computador".into()
    } else {
        format!("Temperaturas: {}", readings.join(" · "))
    }
}

fn processes_page(ui: &mut Ui, snapshot: &Snapshot, shared: &Arc<Shared>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{} processos", snapshot.processes.len())).color(MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Restaurar categorias padrão").clicked() {
                *shared.categories.write() = crate::categories::defaults();
                shared.save_categories();
            }
        });
    });
    ui.add_space(10.0);
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(12.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            egui::Grid::new("tabela-processos-titulo")
                .striped(false)
                .show(ui, |ui| {
                    for heading in [
                        "Aplicativo",
                        "Categoria",
                        "CPU",
                        "Memória",
                        "GPU",
                        "VRAM",
                        "PID",
                    ] {
                        ui.label(RichText::new(heading).size(11.0).strong().color(MUTED));
                    }
                    ui.end_row();
                });
            ui.separator();
            ScrollArea::vertical()
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    egui::Grid::new("tabela-processos")
                        .striped(true)
                        .min_col_width(60.0)
                        .show(ui, |ui| {
                            for process in &snapshot.processes {
                                ui.label(RichText::new(&process.name).color(TEXT))
                                    .on_hover_text(&process.exe);
                                ui.label(
                                    RichText::new(category_name(&process.category)).color(MUTED),
                                );
                                ui.label(RichText::new(format!("{:.1}%", process.cpu)).color(BLUE));
                                ui.label(RichText::new(format_bytes(process.memory)).color(TEXT));
                                ui.label(
                                    RichText::new(if process.gpu > 0.0 {
                                        format!("{:.1}%", process.gpu)
                                    } else {
                                        "—".into()
                                    })
                                    .color(PURPLE),
                                );
                                ui.label(
                                    RichText::new(if process.vram > 0 {
                                        format_bytes(process.vram)
                                    } else {
                                        "—".into()
                                    })
                                    .color(MUTED),
                                );
                                ui.label(RichText::new(process.pid.to_string()).color(MUTED));
                                ui.end_row();
                            }
                        });
                });
        });
    ui.add_space(8.0);
    ui.label(
        RichText::new(
            "A lista é lida localmente pelo Windows. Nenhum processo é encerrado pelo monitor.",
        )
        .size(10.0)
        .color(MUTED),
    );
}

fn energy_page(ui: &mut Ui, snapshot: &Snapshot, shared: &Arc<Shared>, status: &mut String) {
    let settings = shared.settings.read().clone();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let (daily_wh, days, hours, categories) = {
        let energy = shared.energy.lock();
        let days = energy.days();
        let hours = energy.hours();
        let categories = energy.categories(&today);
        let total = days
            .iter()
            .find(|(date, _)| date == &today)
            .map(|(_, bucket)| bucket.wh)
            .unwrap_or(0.0);
        (total, days, hours, categories)
    };
    ui.columns(3, |columns| {
        metric_card(
            &mut columns[0],
            "POTÊNCIA ESTIMADA",
            &format!("{:.0} W", snapshot.power.wall),
            "Estimativa na tomada",
            (snapshot.power.wall / 600.0).min(100.0),
            ORANGE,
        );
        metric_card(
            &mut columns[1],
            "ENERGIA DE HOJE",
            &format!("{:.2} kWh", daily_wh / 1000.0),
            "Integração do tempo em uso",
            (daily_wh / 10000.0).min(100.0) as f32,
            BLUE,
        );
        metric_card(
            &mut columns[2],
            "CUSTO DE HOJE",
            &format!("R$ {:.2}", daily_wh / 1000.0 * settings.price_per_kwh()),
            &format!("Tarifa efetiva R$ {:.2}/kWh", settings.price_per_kwh()),
            0.0,
            GREEN,
        );
    });
    ui.add_space(18.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Histórico diário")
                .size(16.0)
                .strong()
                .color(TEXT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Exportar CSV").clicked() {
                let names = category_names(shared);
                let folder = dirs::document_dir()
                    .unwrap_or_else(std::env::temp_dir)
                    .join("Monitor de sistema");
                let result =
                    shared
                        .energy
                        .lock()
                        .export_csv(&folder, settings.price_per_kwh(), &names);
                match result {
                    Ok(_) => {
                        *status = "Arquivos CSV salvos em Documentos\\Monitor de sistema.".into()
                    }
                    Err(error) => *status = format!("Falha ao exportar: {error}"),
                }
            }
        });
    });
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(12.0)
        .inner_margin(16.0)
        .show(ui, |ui| {
            if days.is_empty() {
                ui.label(
                    RichText::new(
                        "O histórico começa a ser registrado enquanto o aplicativo está aberto.",
                    )
                    .color(MUTED),
                );
            } else {
                ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for (date, bucket) in days.iter().take(30) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(date).color(TEXT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "R$ {:.2}",
                                        bucket.wh / 1000.0 * settings.price_per_kwh()
                                    ))
                                    .color(GREEN),
                                );
                                ui.add_space(20.0);
                                ui.label(
                                    RichText::new(format!("{:.2} kWh", bucket.wh / 1000.0))
                                        .color(BLUE),
                                );
                            });
                        });
                        ui.separator();
                    }
                });
            }
        });
    ui.add_space(12.0);
    ui.columns(2, |columns| {
        columns[0].label(
            RichText::new("Últimas horas")
                .size(15.0)
                .strong()
                .color(TEXT),
        );
        egui::Frame::new()
            .fill(PANEL)
            .corner_radius(12.0)
            .inner_margin(12.0)
            .show(&mut columns[0], |ui| {
                if hours.is_empty() {
                    ui.label(RichText::new("Ainda não há horas registradas.").color(MUTED));
                } else {
                    for (hour, bucket) in hours.iter().take(8) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(hour).color(TEXT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{:.2} kWh", bucket.wh / 1000.0))
                                        .color(BLUE),
                                );
                            });
                        });
                    }
                }
            });
        columns[1].label(
            RichText::new("Consumo de hoje por grupo")
                .size(15.0)
                .strong()
                .color(TEXT),
        );
        egui::Frame::new()
            .fill(PANEL)
            .corner_radius(12.0)
            .inner_margin(12.0)
            .show(&mut columns[1], |ui| {
                if categories.is_empty() {
                    ui.label(
                        RichText::new("Os grupos aparecem após a primeira leitura.").color(MUTED),
                    );
                } else {
                    let mut values = categories.iter().collect::<Vec<_>>();
                    values.sort_by(|a, b| b.1.total_cmp(a.1));
                    for (id, wh) in values.into_iter().take(8) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(category_name(id)).color(TEXT));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(format!("{wh:.2} Wh")).color(GREEN));
                            });
                        });
                    }
                }
            });
    });
    ui.add_space(10.0);
    ui.label(RichText::new("CPU: estimada a partir da carga. GPU: potência do driver NVIDIA quando disponível. Outros componentes: valor fixo configurável. Não substitui medidor de tomada.").size(10.0).color(MUTED));
    if !status.is_empty() {
        ui.label(RichText::new(status.as_str()).size(11.0).color(GREEN));
    }
}

fn hardware_page(ui: &mut Ui, snapshot: &Snapshot, shared: &Arc<Shared>) {
    #[cfg(not(windows))]
    let _ = shared;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Inventário de hardware")
                .size(16.0)
                .strong()
                .color(TEXT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            #[cfg(windows)]
            if ui.button("Atualizar inventário").clicked() {
                load_specs(Arc::clone(shared), true);
            }
            #[cfg(not(windows))]
            ui.label(RichText::new("Inventário completo disponível no Windows 11.").color(MUTED));
        });
    });
    ui.add_space(12.0);
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(12.0)
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.label(RichText::new("Processador").strong().color(BLUE));
            ui.label(
                RichText::new(if snapshot.cpu.name.is_empty() {
                    "Lendo informações do processador…"
                } else {
                    &snapshot.cpu.name
                })
                .color(TEXT),
            );
            ui.label(
                RichText::new(format!(
                    "{} núcleo(s) físico(s) · {} lógico(s)",
                    snapshot.cpu.physical, snapshot.cpu.threads
                ))
                .size(12.0)
                .color(MUTED),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new("Uso por processador lógico")
                    .size(11.0)
                    .color(MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                for (index, usage) in snapshot.cpu.cores.iter().enumerate() {
                    egui::Frame::new()
                        .fill(PANEL_ALT)
                        .corner_radius(6.0)
                        .inner_margin(6.0)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("Núcleo {}", index + 1))
                                    .size(9.0)
                                    .color(MUTED),
                            );
                            ui.add(
                                egui::ProgressBar::new((usage / 100.0).clamp(0.0, 1.0))
                                    .text(format!("{usage:.0}%"))
                                    .desired_width(74.0),
                            );
                        });
                }
            });
            ui.add_space(10.0);
            ui.label(RichText::new("Memória").strong().color(GREEN));
            ui.label(
                RichText::new(format!(
                    "{} instalada(s) · {} em uso",
                    format_bytes(snapshot.memory.total),
                    format_bytes(snapshot.memory.used)
                ))
                .color(TEXT),
            );
            ui.label(
                RichText::new(format!(
                    "Memória virtual: {} de {}",
                    format_bytes(snapshot.memory.swap_used),
                    format_bytes(snapshot.memory.swap_total)
                ))
                .size(11.0)
                .color(MUTED),
            );
            ui.add_space(10.0);
            ui.label(RichText::new("Placas de vídeo").strong().color(PURPLE));
            if snapshot.gpus.is_empty() {
                ui.label(
                    RichText::new("Nenhuma placa de vídeo foi detectada pelas APIs locais.")
                        .color(MUTED),
                );
            } else {
                for gpu in &snapshot.gpus {
                    ui.label(
                        RichText::new(format!(
                            "{} · {} de VRAM",
                            gpu.name,
                            format_bytes(gpu.vram_total)
                        ))
                        .color(TEXT),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Uso {:.0}% · Temperatura {}",
                            gpu.usage,
                            gpu.temperature
                                .map(|value| format!("{value} °C"))
                                .unwrap_or_else(|| "indisponível".into())
                        ))
                        .size(11.0)
                        .color(MUTED),
                    );
                    let power = gpu
                        .power_watts
                        .map(|value| format!("{value:.0} W"))
                        .unwrap_or_else(|| "indisponível".into());
                    let power_limit = gpu
                        .power_limit_watts
                        .map(|value| format!("{value:.0} W"))
                        .unwrap_or_else(|| "indisponível".into());
                    let clock = gpu
                        .clock_mhz
                        .map(|value| format!("{value} MHz"))
                        .unwrap_or_else(|| "indisponível".into());
                    let memory_clock = gpu
                        .memory_clock_mhz
                        .map(|value| format!("{value} MHz"))
                        .unwrap_or_else(|| "indisponível".into());
                    let fan = gpu
                        .fan_percent
                        .map(|value| format!("{value}%"))
                        .unwrap_or_else(|| "indisponível".into());
                    ui.label(
                        RichText::new(format!(
                            "Potência {power} · limite {power_limit} · ventilador {fan}"
                        ))
                        .size(10.0)
                        .color(MUTED),
                    );
                    ui.label(
                        RichText::new(format!("Clock gráfico {clock} · memória {memory_clock}"))
                            .size(10.0)
                            .color(MUTED),
                    );
                    for (engine, load) in &gpu.engines {
                        ui.label(
                            RichText::new(format!("{engine}: {load:.0}%"))
                                .size(10.0)
                                .color(MUTED),
                        );
                    }
                }
            }
            #[cfg(windows)]
            {
                ui.add_space(14.0);
                if shared.specs_loading.load(Ordering::Relaxed) {
                    ui.label(RichText::new("Lendo dados locais do Windows…").color(MUTED));
                } else if shared.specs.read().is_none()
                    && ui
                        .button("Ler placa-mãe, discos, memória e Windows")
                        .clicked()
                {
                    load_specs(Arc::clone(shared), false);
                }
                if let Some(error) = shared.specs_error.read().as_ref() {
                    ui.label(RichText::new(error).color(ORANGE));
                }
                if let Some(specs) = shared.specs.read().as_ref() {
                    show_specs(ui, specs);
                }
            }
        });
    ui.add_space(8.0);
    ui.label(RichText::new("O inventário completo é consultado localmente pelo WMI do Windows. Dados de rede e nome do computador não são exibidos aqui.").size(10.0).color(MUTED));
}

#[cfg(windows)]
fn load_specs(shared: Arc<Shared>, force: bool) {
    if shared.specs_loading.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let result = crate::specs::get(&shared.dir, force);
        match result {
            Ok(value) => {
                *shared.specs.write() = Some(value);
                *shared.specs_error.write() = None;
            }
            Err(error) => *shared.specs_error.write() = Some(error),
        }
        shared.specs_loading.store(false, Ordering::Relaxed);
    });
}

#[cfg(windows)]
fn show_specs(ui: &mut Ui, value: &serde_json::Value) {
    let entries = [
        (
            "Placa-mãe",
            value.pointer("/board/product").and_then(|v| v.as_str()),
        ),
        (
            "Fabricante",
            value.pointer("/board/maker").and_then(|v| v.as_str()),
        ),
        (
            "Versão do Windows",
            value.pointer("/os/name").and_then(|v| v.as_str()),
        ),
        (
            "Compilação",
            value.pointer("/os/build").and_then(|v| v.as_str()),
        ),
    ];
    ui.add_space(12.0);
    for (label, text) in entries {
        if let Some(text) = text.filter(|text| !text.trim().is_empty()) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{label}: ")).color(MUTED));
                ui.label(RichText::new(text).color(TEXT));
            });
        }
    }
    if let Some(disks) = value.get("disks").and_then(|v| v.as_array()) {
        ui.add_space(6.0);
        ui.label(RichText::new("Unidades").strong().color(ORANGE));
        for disk in disks {
            if let Some(name) = disk.get("name").and_then(|v| v.as_str()) {
                ui.label(RichText::new(name).color(TEXT));
            }
        }
    }
}

fn settings_page(ui: &mut Ui, shared: &Arc<Shared>, status: &mut String) {
    let mut settings = shared.settings.read().clone();
    egui::Frame::new().fill(PANEL).corner_radius(12.0).inner_margin(18.0).show(ui, |ui| {
        ui.set_max_width(740.0);
        ui.label(RichText::new("Coleta e energia").size(16.0).strong().color(TEXT));
        ui.add_space(8.0);
        ui.label("Intervalo de atualização");
        ui.add(egui::Slider::new(&mut settings.interval_ms, 1000..=5000).step_by(500.0).suffix(" ms"));
        ui.add_space(10.0);
        ui.label("Tarifa de energia");
        ui.add(egui::Slider::new(&mut settings.tariff, 0.0..=2.5).step_by(0.01).prefix("R$ ").suffix("/kWh"));
        ui.horizontal(|ui| {
            ui.label("Bandeira tarifária");
            egui::ComboBox::from_id_salt("bandeira-tarifaria")
                .selected_text(flag_name(&settings.flag))
                .show_ui(ui, |ui| {
                    for (id, name) in [("verde", "Verde"), ("amarela", "Amarela"), ("vermelha1", "Vermelha 1"), ("vermelha2", "Vermelha 2")] {
                        ui.selectable_value(&mut settings.flag, id.to_string(), name);
                    }
                });
        });
        ui.label("Impostos sobre energia");
        ui.add(egui::Slider::new(&mut settings.tax_pct, 0.0..=60.0).step_by(0.5).suffix("%"));
        ui.add_space(10.0);
        ui.label("Potência fixa estimada dos demais componentes");
        ui.add(egui::Slider::new(&mut settings.base_watts, 0.0..=300.0).step_by(5.0).suffix(" W"));
        ui.label("Eficiência estimada da fonte");
        ui.add(egui::Slider::new(&mut settings.psu_eff, 0.5..=1.0).step_by(0.01).custom_formatter(|value, _| format!("{:.0}%", value * 100.0)));
        ui.label("Potência do monitor (opcional)");
        ui.add(egui::Slider::new(&mut settings.monitor_watts, 0.0..=150.0).step_by(5.0).suffix(" W"));
        ui.add_space(14.0);
        if ui.button("Salvar ajustes").clicked() {
            *shared.settings.write() = settings.clone();
            shared.save_settings();
            *status = "Ajustes salvos neste computador.".into();
        }
        ui.add_space(8.0);
        ui.label(RichText::new("O aplicativo não usa serviços remotos, telemetria, conta ou verificação automática de atualizações.").size(10.0).color(MUTED));
    });
    if !status.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(status.as_str()).color(GREEN));
    }
}

fn metric_card(
    ui: &mut Ui,
    title: &str,
    value: &str,
    subtitle: &str,
    percent_value: f32,
    color: Color32,
) {
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(12.0)
        .inner_margin(16.0)
        .show(ui, |ui| {
            ui.set_min_height(112.0);
            ui.label(RichText::new(title).size(10.0).strong().color(MUTED));
            ui.add_space(4.0);
            ui.label(RichText::new(value).size(27.0).strong().color(TEXT));
            ui.add_space(2.0);
            ui.label(RichText::new(subtitle).size(10.0).color(MUTED));
            ui.add_space(8.0);
            let fraction = (percent_value / 100.0).clamp(0.0, 1.0);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 5.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, 3.0, Color32::from_rgb(38, 48, 64));
            if fraction > 0.0 {
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(
                        rect.min,
                        Vec2::new(rect.width() * fraction, rect.height()),
                    ),
                    3.0,
                    color,
                );
            }
        });
}

fn history_chart(ui: &mut Ui, history: &[HistPoint]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 185.0), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 12.0, PANEL);
    let inner = rect.shrink2(Vec2::new(18.0, 16.0));
    for step in 0..=4 {
        let y = inner.top() + inner.height() * step as f32 / 4.0;
        painter.line_segment(
            [Pos2::new(inner.left(), y), Pos2::new(inner.right(), y)],
            Stroke::new(1.0, Color32::from_rgb(38, 48, 64)),
        );
    }
    if history.len() < 2 {
        return;
    }
    let draw_series = |values: Vec<f32>, color: Color32| {
        let count = values.len().max(2);
        let points = values
            .into_iter()
            .enumerate()
            .map(|(index, value)| {
                let x = inner.left() + inner.width() * index as f32 / (count - 1) as f32;
                let y = inner.bottom() - inner.height() * value.clamp(0.0, 100.0) / 100.0;
                Pos2::new(x, y)
            })
            .collect::<Vec<_>>();
        if points.len() > 1 {
            painter.add(Shape::line(points, Stroke::new(2.0, color)));
        }
    };
    draw_series(history.iter().map(|point| point.cpu).collect(), BLUE);
    draw_series(history.iter().map(|point| point.memory).collect(), GREEN);
    draw_series(history.iter().map(|point| point.gpu).collect(), PURPLE);
}

fn legend(ui: &mut Ui, label: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.colored_label(color, "●");
        ui.label(RichText::new(label).size(10.0).color(MUTED));
    });
}

fn mini_metric(ui: &mut Ui, label: &str, value: f32, color: Color32) {
    egui::Frame::new()
        .fill(PANEL)
        .corner_radius(10.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.label(RichText::new(label).size(10.0).strong().color(MUTED));
            ui.label(
                RichText::new(format!("{value:.0}%"))
                    .size(21.0)
                    .strong()
                    .color(color),
            );
            ui.add(
                egui::ProgressBar::new((value / 100.0).clamp(0.0, 1.0))
                    .fill(color)
                    .desired_width(72.0),
            );
        });
}

fn category_name(id: &str) -> String {
    let translated = match id {
        "unreal" => Some("Unreal Engine"),
        "unity" => Some("Unity"),
        "godot" => Some("Godot"),
        "blender" => Some("Blender"),
        "design" => Some("Criação e design"),
        "adobe" => Some("Adobe"),
        "ai" => Some("IA e assistentes"),
        "dev" => Some("Desenvolvimento"),
        "browsers" => Some("Navegadores"),
        "productivity" => Some("Produtividade"),
        "comms" => Some("Comunicação"),
        "media" => Some("Mídia e transmissão"),
        "launchers" => Some("Lojas de jogos"),
        "games" => Some("Jogos"),
        "drivers" => Some("Drivers e utilitários"),
        "system" => Some("Windows"),
        "other" => Some("Outros aplicativos"),
        _ => None,
    };
    translated
        .map(str::to_string)
        .unwrap_or_else(|| id.to_string())
}

fn category_names(shared: &Arc<Shared>) -> BTreeMap<String, String> {
    let mut names = shared
        .categories
        .read()
        .iter()
        .map(|category| (category.id.clone(), category_name(&category.id)))
        .collect::<BTreeMap<_, _>>();
    names.insert(BASE.into(), "Base do computador".into());
    names.insert(crate::categories::OTHER.into(), "Outros aplicativos".into());
    names.insert(crate::categories::SYSTEM.into(), "Windows".into());
    names
}

fn format_bytes(bytes: u64) -> String {
    if bytes >= 1_000_000_000 {
        format!("{:.1} GB", bytes as f64 / 1_000_000_000.0).replace('.', ",")
    } else if bytes >= 1_000_000 {
        format!("{:.0} MB", bytes as f64 / 1_000_000.0)
    } else {
        format!("{:.0} KB", bytes as f64 / 1_000.0)
    }
}

fn percent(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        used as f32 * 100.0 / total as f32
    }
}

fn flag_name(flag: &str) -> &'static str {
    match flag {
        "amarela" => "Amarela",
        "vermelha1" => "Vermelha 1",
        "vermelha2" => "Vermelha 2",
        _ => "Verde",
    }
}

impl Drop for NativeApp {
    fn drop(&mut self) {
        self.shared.save_energy();
    }
}
