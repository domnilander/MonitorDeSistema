#[derive(Clone, Debug, PartialEq)]
pub struct ThermalSensor {
    pub label: String,
    pub celsius: f32,
}

#[cfg(windows)]
pub fn spawn(shared: std::sync::Arc<crate::settings::Shared>) {
    use std::thread;
    use std::time::Duration;

    let _ = thread::Builder::new()
        .name("monitor-temperaturas-locais".into())
        .spawn(move || loop {
            *shared.thermal_sensors.write() = read_acpi_thermal_zones();
            thread::sleep(Duration::from_secs(5));
        });
}

#[cfg(windows)]
fn read_acpi_thermal_zones() -> Vec<ThermalSensor> {
    use serde::Deserialize;
    use wmi::WMIConnection;

    #[derive(Deserialize)]
    #[allow(non_camel_case_types)]
    #[serde(rename_all = "PascalCase")]
    struct MSAcpi_ThermalZoneTemperature {
        current_temperature: Option<u32>,
        instance_name: Option<String>,
    }

    let Ok(connection) = WMIConnection::with_namespace_path("ROOT\\WMI") else {
        return Vec::new();
    };
    let Ok(mut rows) = connection.query::<MSAcpi_ThermalZoneTemperature>() else {
        return Vec::new();
    };

    rows.sort_by(|left, right| {
        left.instance_name
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .cmp(
                &right
                    .instance_name
                    .as_deref()
                    .unwrap_or_default()
                    .to_ascii_lowercase(),
            )
    });

    rows.into_iter()
        .filter_map(|row| row.current_temperature.map(decikelvin_to_celsius))
        .filter(|value| (-10.0..=150.0).contains(value))
        .enumerate()
        .map(|(index, celsius)| ThermalSensor {
            label: format!("Zona térmica {} (ACPI)", index + 1),
            celsius,
        })
        .collect()
}

#[cfg(any(windows, test))]
fn decikelvin_to_celsius(value: u32) -> f32 {
    value as f32 / 10.0 - 273.15
}

#[cfg(test)]
mod tests {
    use super::decikelvin_to_celsius;

    #[test]
    fn converte_decikelvin_para_celsius() {
        assert!((decikelvin_to_celsius(2982) - 25.05).abs() < 0.01);
    }
}
