//! **The machine a run found**, `machine.json`, taken by EinAf when a run
//! starts: what `utils/bench_env.sh` prints of the processor (its model, the
//! cores the process may run on, the governor, the turbo, the load), the
//! power source, the memory, and what that script has no line for, the GPU:
//! its memory free and taken, and the driver. The backend the binding
//! loaded is each call's envelope's (`runtime.backend`).
//!
//! **A record taken on battery says so** ([`Machine::on_battery`]), and no
//! wall clock of such a record is shown in a table. Every figure is read
//! from `/proc` and `/sys` and from `nvidia-smi` where it is at hand; a
//! figure that cannot be read is `null`, never guessed.

use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::MACHINE_SCHEMA;

/// **The machine, as a run found it.**
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    /// [`MACHINE_SCHEMA`].
    pub schema: String,
    /// When it was taken: seconds since the epoch, and as a UTC date and time.
    pub taken_at: u64,
    pub taken_at_utc: String,
    /// The kernel's release, `/proc/sys/kernel/osrelease`.
    pub os: Option<String>,
    pub cpu: Cpu,
    pub memory: Memory,
    pub power: Power,
    /// Each GPU `nvidia-smi` lists; `null` where it is not at hand.
    pub gpu: Option<Vec<Gpu>>,
}

/// The processor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cpu {
    pub model: Option<String>,
    /// The machine's logical processors.
    pub threads: Option<usize>,
    /// The processors this process may run on, as `/proc/self/status` lists
    /// them, and how many.
    pub allowed: Option<String>,
    pub allowed_count: Option<usize>,
    /// A hybrid processor's performance cores and efficient cores, as the
    /// kernel lists them; `null` where it lists none.
    pub p_cores: Option<String>,
    pub e_cores: Option<String>,
    /// Each governor the processors run under.
    pub governors: Vec<String>,
    /// Whether turbo is on (`intel_pstate`'s `no_turbo` is 0).
    pub turbo: Option<bool>,
    /// The load average over 1, 5 and 15 minutes.
    pub load: Option<[f64; 3]>,
}

/// The memory, in MiB.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    pub total_mib: Option<u64>,
    pub available_mib: Option<u64>,
}

/// The power supply.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Power {
    /// `ac`, `battery`, or `unknown` where the machine lists no mains supply.
    pub source: String,
    /// Each supply: its name, its type, and a mains supply's `online` or a
    /// battery's status.
    pub supplies: Vec<Supply>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Supply {
    pub name: String,
    pub kind: String,
    pub online: Option<bool>,
    pub status: Option<String>,
}

/// One GPU, as `nvidia-smi` reports it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gpu {
    pub name: String,
    pub driver: String,
    pub memory_total_mib: Option<u64>,
    pub memory_used_mib: Option<u64>,
    pub memory_free_mib: Option<u64>,
}

impl Machine {
    /// Whether the run was on battery: a table shows none of its wall clocks.
    pub fn on_battery(&self) -> bool {
        self.power.source == "battery"
    }
}

fn read(path: &str) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
}

/// **Take the machine now.**
pub fn take() -> Machine {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let cpuinfo = read("/proc/cpuinfo").unwrap_or_default();
    let model = cpuinfo.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        (k.trim() == "model name").then(|| v.trim().to_string())
    });
    let threads = cpuinfo
        .lines()
        .filter(|l| l.split(':').next().map(str::trim) == Some("processor"))
        .count();
    let allowed = read("/proc/self/status").and_then(|s| {
        s.lines().find_map(|l| {
            l.strip_prefix("Cpus_allowed_list:")
                .map(|v| v.trim().to_string())
        })
    });
    let mut governors: Vec<String> = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/sys/devices/system/cpu") {
        for e in entries.flatten() {
            let g = e.path().join("cpufreq/scaling_governor");
            if let Ok(v) = std::fs::read_to_string(&g) {
                let v = v.trim().to_string();
                if !governors.contains(&v) {
                    governors.push(v);
                }
            }
        }
    }
    governors.sort();
    let turbo = read("/sys/devices/system/cpu/intel_pstate/no_turbo").map(|v| v == "0");
    let load = read("/proc/loadavg").and_then(|s| {
        let v: Vec<f64> = s
            .split_whitespace()
            .take(3)
            .filter_map(|x| x.parse().ok())
            .collect();
        (v.len() == 3).then(|| [v[0], v[1], v[2]])
    });
    let meminfo = read("/proc/meminfo").unwrap_or_default();
    let mem = |key: &str| {
        meminfo.lines().find_map(|l| {
            let v = l.strip_prefix(key)?.strip_prefix(':')?;
            let kb: u64 = v.split_whitespace().next()?.parse().ok()?;
            Some(kb / 1024)
        })
    };
    Machine {
        schema: MACHINE_SCHEMA.to_string(),
        taken_at: now,
        taken_at_utc: utc(now),
        os: read("/proc/sys/kernel/osrelease"),
        cpu: Cpu {
            model,
            threads: (threads > 0).then_some(threads),
            allowed,
            allowed_count: std::thread::available_parallelism().ok().map(|n| n.get()),
            p_cores: read("/sys/devices/cpu_core/cpus"),
            e_cores: read("/sys/devices/cpu_atom/cpus"),
            governors,
            turbo,
            load,
        },
        memory: Memory {
            total_mib: mem("MemTotal"),
            available_mib: mem("MemAvailable"),
        },
        power: power(Path::new("/sys/class/power_supply")),
        gpu: gpu(),
    }
}

/// **The power supply** under `dir`: on AC where a mains supply is online,
/// on battery where the machine has mains supplies and none is.
pub fn power(dir: &Path) -> Power {
    let mut supplies = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            let at = |f: &str| {
                std::fs::read_to_string(p.join(f))
                    .ok()
                    .map(|s| s.trim().to_string())
            };
            let Some(kind) = at("type") else { continue };
            supplies.push(Supply {
                name: e.file_name().to_string_lossy().into_owned(),
                online: (kind == "Mains").then(|| at("online").as_deref() == Some("1")),
                status: (kind == "Battery").then(|| at("status")).flatten(),
                kind,
            });
        }
    }
    supplies.sort_by(|a, b| a.name.cmp(&b.name));
    let mains: Vec<&Supply> = supplies.iter().filter(|s| s.kind == "Mains").collect();
    let source = if mains.is_empty() {
        "unknown"
    } else if mains.iter().any(|s| s.online == Some(true)) {
        "ac"
    } else {
        "battery"
    };
    Power {
        source: source.to_string(),
        supplies,
    }
}

/// Each GPU `nvidia-smi` lists, read and nothing asked of the device.
fn gpu() -> Option<Vec<Gpu>> {
    let out = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,driver_version,memory.total,memory.used,memory.free",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    Some(
        text.lines()
            .filter_map(|l| {
                let f: Vec<&str> = l.split(',').map(str::trim).collect();
                (f.len() == 5).then(|| Gpu {
                    name: f[0].to_string(),
                    driver: f[1].to_string(),
                    memory_total_mib: f[2].parse().ok(),
                    memory_used_mib: f[3].parse().ok(),
                    memory_free_mib: f[4].parse().ok(),
                })
            })
            .collect(),
    )
}

/// Seconds since the epoch as a UTC date and time, `YYYY-MM-DDTHH:MM:SSZ`.
pub fn utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        rem % 3_600 / 60,
        rem % 60
    )
}

/// Today's date, UTC, `YYYY-MM-DD`: what an index line is dated with.
pub fn today() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    utc(now)[..10].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_is_read_off_seconds_since_the_epoch() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_798_457_663), "2026-12-28T11:34:23Z");
    }

    #[test]
    fn the_power_source_is_read_off_the_mains_supplies() {
        let dir = std::env::temp_dir().join(format!("einaf-power-{}", std::process::id()));
        let supply = |name: &str, kind: &str, file: &str, value: &str| {
            let d = dir.join(name);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("type"), format!("{kind}\n")).unwrap();
            std::fs::write(d.join(file), format!("{value}\n")).unwrap();
        };
        assert_eq!(power(&dir).source, "unknown");
        supply("BAT1", "Battery", "status", "Discharging");
        supply("ACAD", "Mains", "online", "0");
        let p = power(&dir);
        assert_eq!(p.source, "battery");
        assert_eq!(p.supplies[1].status.as_deref(), Some("Discharging"));
        supply("ACAD", "Mains", "online", "1");
        assert_eq!(power(&dir).source, "ac");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
