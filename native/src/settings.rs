use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use parking_lot::{Mutex, RwLock};
use serde::{Deserialize, Serialize};

use crate::categories::{self, Category};
use crate::collector::{HistPoint, Snapshot};
use crate::energy::Energy;
use crate::thermal::ThermalSensor;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub interval_ms: u64,
    pub tariff: f64,
    pub tax_pct: f64,
    pub flag: String,
    pub base_watts: f64,
    pub psu_eff: f64,
    pub monitor_watts: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            interval_ms: 1000,
            tariff: 0.78938,
            tax_pct: 23.0,
            flag: "verde".into(),
            base_watts: 55.0,
            psu_eff: 0.90,
            monitor_watts: 0.0,
        }
    }
}

impl Settings {
    pub fn price_per_kwh(&self) -> f64 {
        let extra = match self.flag.as_str() {
            "amarela" => 0.01885,
            "vermelha1" => 0.04463,
            "vermelha2" => 0.07877,
            _ => 0.0,
        };
        (self.tariff + extra) / (1.0 - self.tax_pct.clamp(0.0, 60.0) / 100.0)
    }
}

pub struct Shared {
    pub dir: PathBuf,
    pub snapshot: RwLock<Snapshot>,
    pub history: RwLock<VecDeque<HistPoint>>,
    pub settings: RwLock<Settings>,
    pub categories: RwLock<Vec<Category>>,
    pub energy: Mutex<Energy>,
    pub detailed: AtomicBool,
    pub thermal_sensors: RwLock<Vec<ThermalSensor>>,
    #[cfg(windows)]
    pub specs: RwLock<Option<serde_json::Value>>,
    #[cfg(windows)]
    pub specs_error: RwLock<Option<String>>,
    #[cfg(windows)]
    pub specs_loading: AtomicBool,
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &PathBuf) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

impl Shared {
    pub fn load() -> Self {
        // Keep the established folder so settings, categories and energy history survive
        // the switch from the previous release. No data is sent outside this folder.
        let dir = dirs::config_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("com.kromaverso.monitor-de-sistema");
        let _ = std::fs::create_dir_all(&dir);
        let settings = read_json(&dir.join("settings.json")).unwrap_or_default();
        let categories =
            read_json(&dir.join("categories.json")).unwrap_or_else(categories::defaults);
        let energy = Energy::load(dir.join("energy.json"));
        Self {
            dir,
            snapshot: RwLock::new(Snapshot::default()),
            history: RwLock::new(VecDeque::with_capacity(180)),
            settings: RwLock::new(settings),
            categories: RwLock::new(categories),
            energy: Mutex::new(energy),
            detailed: AtomicBool::new(true),
            thermal_sensors: RwLock::new(Vec::new()),
            #[cfg(windows)]
            specs: RwLock::new(None),
            #[cfg(windows)]
            specs_error: RwLock::new(None),
            #[cfg(windows)]
            specs_loading: AtomicBool::new(false),
        }
    }

    pub fn save_settings(&self) {
        save_json(&self.dir.join("settings.json"), &*self.settings.read());
    }

    pub fn save_categories(&self) {
        save_json(&self.dir.join("categories.json"), &*self.categories.read());
    }

    pub fn save_energy(&self) {
        self.energy.lock().save();
    }
}

fn save_json<T: Serialize>(path: &PathBuf, value: &T) {
    if let Ok(text) = serde_json::to_string_pretty(value) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, text).is_ok() {
            let _ = std::fs::rename(tmp, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tarifa_e_impostos_sao_calculados_em_reais() {
        let settings = Settings {
            tariff: 1.0,
            tax_pct: 0.0,
            flag: "verde".into(),
            ..Settings::default()
        };
        assert!((settings.price_per_kwh() - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn preco_nao_divide_por_imposto_acima_do_limite() {
        let settings = Settings {
            tariff: 1.0,
            tax_pct: 90.0,
            flag: "verde".into(),
            ..Settings::default()
        };
        assert!((settings.price_per_kwh() - 2.5).abs() < f64::EPSILON);
    }
}
