use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

use crate::categories;
use crate::energy::{Power, Share};
use crate::settings::Shared;

const HISTORY_LIMIT: usize = 180;

#[derive(Clone, Default)]
pub struct Cpu {
    pub name: String,
    pub usage: f32,
    pub cores: Vec<f32>,
    pub mhz: u32,
    pub threads: usize,
    pub physical: usize,
}

#[derive(Clone, Default)]
pub struct Memory {
    pub used: u64,
    pub total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
}

#[derive(Clone, Default)]
pub struct GpuMetric {
    pub name: String,
    pub usage: f32,
    pub vram_used: u64,
    pub vram_total: u64,
    pub temperature: Option<u32>,
    pub power_watts: Option<f32>,
    pub power_limit_watts: Option<f32>,
    pub clock_mhz: Option<u32>,
    pub memory_clock_mhz: Option<u32>,
    pub fan_percent: Option<u32>,
    pub engines: Vec<(String, f32)>,
}

#[derive(Clone, Default)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub exe: String,
    pub category: String,
    pub cpu: f32,
    pub memory: u64,
    pub gpu: f32,
    pub vram: u64,
}

#[derive(Clone, Default)]
pub struct Group {
    pub id: String,
    pub cpu: f32,
    pub memory: u64,
    pub gpu: f32,
    pub vram: u64,
    pub count: usize,
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub timestamp: u64,
    pub cpu: Cpu,
    pub memory: Memory,
    pub gpus: Vec<GpuMetric>,
    pub groups: Vec<Group>,
    pub processes: Vec<Process>,
    pub power: Power,
}

#[derive(Clone, Copy)]
pub struct HistPoint {
    pub timestamp: u64,
    pub cpu: f32,
    pub gpu: f32,
    pub memory: f32,
}

pub fn spawn(shared: Arc<Shared>) {
    #[cfg(windows)]
    crate::thermal::spawn(Arc::clone(&shared));

    let _ = thread::Builder::new()
        .name("monitor-coleta-local".into())
        .spawn(move || run(shared));
}

fn run(shared: Arc<Shared>) {
    let mut system = System::new();
    system.refresh_cpu_all();
    system.refresh_memory();
    let base_mhz = system
        .cpus()
        .first()
        .map(|cpu| cpu.frequency() as u32)
        .unwrap_or(0);
    let cpu_name = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .unwrap_or_default();
    let physical = system.physical_core_count().unwrap_or(0);
    let mut scan_counter = 0_u32;
    let mut last_groups = Vec::new();
    let mut last_processes = Vec::new();
    let mut category_cache: HashMap<u32, String> = HashMap::new();

    #[cfg(windows)]
    let gpu_reader = crate::gpu::GpuReader::new();

    loop {
        let settings = shared.settings.read().clone();
        let detailed = shared.detailed.load(std::sync::atomic::Ordering::Relaxed);
        system.refresh_cpu_usage();
        system.refresh_memory();
        scan_counter = scan_counter.wrapping_add(1);

        #[cfg(windows)]
        let (gpus, gpu_by_pid) = {
            let sample = gpu_reader.sample();
            let metrics = gpu_reader
                .adapters
                .iter()
                .map(|adapter| {
                    let (usage, vram_used, engines) = sample
                        .per_adapter
                        .get(&adapter.luid)
                        .cloned()
                        .unwrap_or_default();
                    let nv = gpu_reader.nv(&adapter.name);
                    GpuMetric {
                        name: adapter.name.clone(),
                        usage,
                        vram_used,
                        vram_total: adapter.vram_total,
                        temperature: nv.temp,
                        power_watts: nv.power,
                        power_limit_watts: nv.power_limit,
                        clock_mhz: nv.clock,
                        memory_clock_mhz: nv.mem_clock,
                        fan_percent: nv.fan,
                        engines: engines.into_iter().take(5).collect(),
                    }
                })
                .collect::<Vec<_>>();
            (metrics, sample.per_pid)
        };
        #[cfg(not(windows))]
        let (gpus, gpu_by_pid): (Vec<GpuMetric>, HashMap<u32, (f32, u64)>) =
            (Vec::new(), HashMap::new());

        let scan_processes = detailed || scan_counter.is_multiple_of(3);
        if scan_processes {
            system.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing()
                    .with_cpu()
                    .with_memory()
                    .with_exe(UpdateKind::OnlyIfNotSet),
            );
            let categories = shared.categories.read().clone();
            category_cache.retain(|pid, _| system.process(sysinfo::Pid::from_u32(*pid)).is_some());
            let thread_count = system.cpus().len().max(1) as f32;
            let mut by_category: HashMap<String, Group> = HashMap::new();
            let mut processes = Vec::new();

            for (pid, process) in system.processes() {
                let pid = pid.as_u32();
                if pid == 0 {
                    continue;
                }
                let (gpu_usage, vram) = gpu_by_pid.get(&pid).copied().unwrap_or_default();
                let name = process
                    .name()
                    .to_string_lossy()
                    .trim_end_matches(".exe")
                    .to_string();
                let exe = process
                    .exe()
                    .map(|path| path.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let category = category_cache
                    .entry(pid)
                    .or_insert_with(|| {
                        categories::classify(
                            &categories,
                            &name.to_ascii_lowercase(),
                            &exe.to_ascii_lowercase(),
                        )
                    })
                    .clone();
                let cpu = process.cpu_usage() / thread_count;
                let group = by_category
                    .entry(category.clone())
                    .or_insert_with(|| Group {
                        id: category.clone(),
                        ..Group::default()
                    });
                group.cpu += cpu;
                group.memory = group.memory.saturating_add(process.memory());
                group.gpu += gpu_usage;
                group.vram = group.vram.saturating_add(vram);
                group.count += 1;

                if detailed {
                    processes.push(Process {
                        pid,
                        name,
                        exe,
                        category,
                        cpu,
                        memory: process.memory(),
                        gpu: gpu_usage,
                        vram,
                    });
                }
            }

            last_groups = by_category.into_values().collect();
            last_groups.sort_by(|a, b| (b.cpu + b.gpu).total_cmp(&(a.cpu + a.gpu)));
            processes.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
            last_processes = processes;
        }

        let memory = Memory {
            used: system.used_memory(),
            total: system.total_memory(),
            swap_used: system.used_swap(),
            swap_total: system.total_swap(),
        };
        let cpu = Cpu {
            name: cpu_name.clone(),
            usage: system.global_cpu_usage(),
            cores: system.cpus().iter().map(|core| core.cpu_usage()).collect(),
            mhz: base_mhz,
            threads: system.cpus().len(),
            physical,
        };
        let gpu_usage = gpus.iter().map(|gpu| gpu.usage).fold(0.0_f32, f32::max);
        let cpu_watts = 25.0 + cpu.usage * 1.6;
        let gpu_watts = gpus.iter().filter_map(|gpu| gpu.power_watts).sum::<f32>();
        let efficiency = settings.psu_eff.clamp(0.5, 1.0) as f32;
        let rest = settings.base_watts.max(0.0) as f32;
        let monitor = settings.monitor_watts.max(0.0) as f32;
        let power = Power {
            cpu: cpu_watts,
            cpu_measured: false,
            gpu: gpu_watts,
            rest,
            monitor,
            wall: (cpu_watts + gpu_watts + rest) / efficiency + monitor,
        };
        let shares = last_groups
            .iter()
            .map(|group| Share {
                id: group.id.clone(),
                cpu: group.cpu,
                gpu: group.gpu,
            })
            .collect::<Vec<_>>();
        shared.energy.lock().add(&power, efficiency as f64, &shares);

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;
        let snapshot = Snapshot {
            timestamp,
            cpu,
            memory: memory.clone(),
            gpus,
            groups: last_groups.clone(),
            processes: last_processes.clone(),
            power,
        };
        let gpu_for_history = gpu_usage;
        let point = HistPoint {
            timestamp,
            cpu: snapshot.cpu.usage,
            gpu: gpu_for_history,
            memory: if memory.total > 0 {
                memory.used as f32 * 100.0 / memory.total as f32
            } else {
                0.0
            },
        };
        *shared.snapshot.write() = snapshot;
        let mut history = shared.history.write();
        history.push_back(point);
        while history.len() > HISTORY_LIMIT {
            history.pop_front();
        }
        drop(history);

        thread::sleep(Duration::from_millis(
            settings.interval_ms.clamp(1000, 5000),
        ));
    }
}
