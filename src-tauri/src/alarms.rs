//! Alarmes de métricas: regras, operadores e avaliação pura.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::UiEvent;

/// Número máximo de disparos guardados no histórico.
pub const HISTORY_LIMIT: usize = 200;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Metric {
    #[serde(rename = "heartRate")]
    HeartRate,
    #[serde(rename = "spo2")]
    SpO2,
    #[serde(rename = "stress")]
    Stress,
    #[serde(rename = "steps")]
    Steps,
    #[serde(rename = "calories")]
    Calories,
    #[serde(rename = "sleep")]
    Sleep,
    #[serde(rename = "battery")]
    Battery,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Op {
    Above,
    Below,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub id: String,
    pub metric: Metric,
    pub op: Op,
    pub threshold: f64,
    pub interval_minutes: u32,
    pub enabled: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AlarmEvent {
    pub id: String,
    pub rule_id: String,
    pub metric: Metric,
    pub message: String,
    pub timestamp: u64,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Persisted {
    pub rules: Vec<Rule>,
    pub history: Vec<AlarmEvent>,
    pub unread: u32,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AlarmState {
    pub rules: Vec<Rule>,
    pub history: Vec<AlarmEvent>,
    pub unread: u32,
}

pub fn metric_label(metric: Metric) -> &'static str {
    match metric {
        Metric::HeartRate => "Batimentos",
        Metric::SpO2 => "Oxigenação",
        Metric::Stress => "Estresse",
        Metric::Steps => "Passos",
        Metric::Calories => "Calorias",
        Metric::Sleep => "Sono",
        Metric::Battery => "Bateria",
    }
}

pub fn metric_unit(metric: Metric) -> &'static str {
    match metric {
        Metric::HeartRate => "bpm",
        Metric::SpO2 | Metric::Battery => "%",
        Metric::Stress => "",
        Metric::Steps => "passos",
        Metric::Calories => "kcal",
        Metric::Sleep => "min",
    }
}

/// O valor numérico da métrica presente no evento, ignorando leituras nulas/zero.
pub(crate) fn metric_value(event: &UiEvent, metric: Metric) -> Option<f64> {
    match (event, metric) {
        (UiEvent::Stats { heart_rate: Some(bpm), .. }, Metric::HeartRate) if *bpm > 0 => Some(f64::from(*bpm)),
        (UiEvent::Day { heart_avg: Some(bpm), .. }, Metric::HeartRate) if *bpm > 0 => Some(f64::from(*bpm)),
        (UiEvent::Day { steps: Some(steps), .. }, Metric::Steps) => Some(f64::from(*steps)),
        (UiEvent::Day { calories: Some(calories), .. }, Metric::Calories) => Some(f64::from(*calories)),
        (UiEvent::Day { spo2_avg: Some(spo2), .. }, Metric::SpO2) => Some(f64::from(*spo2)),
        (UiEvent::Day { stress_avg: Some(stress), .. }, Metric::Stress) => Some(f64::from(*stress)),
        (UiEvent::Spo2 { value, .. }, Metric::SpO2) => Some(f64::from(*value)),
        (UiEvent::Sleep { total, .. }, Metric::Sleep) => Some(f64::from(*total)),
        (UiEvent::Battery { level, .. }, Metric::Battery) => Some(f64::from(*level)),
        _ => None,
    }
}

/// Medições avulsas antigas são relidas do disco a cada abertura e não devem disparar alarme.
const SAMPLE_MAX_AGE: u64 = 24 * 60 * 60;

pub(crate) fn stale(event: &UiEvent, now: u64) -> bool {
    matches!(event, UiEvent::Spo2 { timestamp, .. } if now.saturating_sub(u64::from(*timestamp)) > SAMPLE_MAX_AGE)
}

pub fn satisfied(op: Op, threshold: f64, value: f64) -> bool {
    match op {
        Op::Above => value > threshold,
        Op::Below => value < threshold,
    }
}

pub fn cooldown_elapsed(last_fired: Option<u64>, now: u64, interval_minutes: u32) -> bool {
    match last_fired {
        None => true,
        Some(t) => now.saturating_sub(t) >= u64::from(interval_minutes) * 60,
    }
}

pub fn should_fire(rule: &Rule, last_fired: Option<u64>, now: u64, value: f64) -> bool {
    rule.enabled && satisfied(rule.op, rule.threshold, value) && cooldown_elapsed(last_fired, now, rule.interval_minutes)
}

/// "112 bpm", "95%", "40" — espaço antes de unidade de palavra, `%` colado.
fn value_text(value: f64, unit: &str) -> String {
    match unit {
        "" => format!("{value}"),
        "%" => format!("{value}%"),
        _ => format!("{value} {unit}"),
    }
}

pub fn describe(rule: &Rule, value: f64) -> String {
    let unit = metric_unit(rule.metric);
    let dir = match rule.op {
        Op::Above => "acima",
        Op::Below => "abaixo",
    };
    format!(
        "{}: {} ({} de {})",
        metric_label(rule.metric),
        value_text(value, unit),
        dir,
        value_text(rule.threshold, unit),
    )
}

struct Inner {
    persisted: Persisted,
    last_fired: HashMap<String, u64>,
    path: PathBuf,
}

pub struct Alarms(Mutex<Inner>);

fn now_seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Alarms {
    pub fn load(path: PathBuf) -> Self {
        let persisted = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Alarms(Mutex::new(Inner { persisted, last_fired: HashMap::new(), path }))
    }

    fn persist(inner: &mut Inner) -> Result<(), String> {
        if let Some(dir) = inner.path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string(&inner.persisted).map_err(|e| e.to_string())?;
        std::fs::write(&inner.path, json).map_err(|e| e.to_string())
    }

    pub fn state(&self) -> AlarmState {
        let inner = self.0.lock().unwrap();
        AlarmState {
            rules: inner.persisted.rules.clone(),
            history: inner.persisted.history.clone(),
            unread: inner.persisted.unread,
        }
    }

    pub fn unread(&self) -> u32 {
        self.0.lock().unwrap().persisted.unread
    }

    /// Avalia o evento contra as regras ativas e dispara notificações.
    pub(crate) fn apply(&self, app: &AppHandle, event: &UiEvent) {
        let now = now_seconds();
        if stale(event, now) {
            return;
        }
        let fired: Vec<AlarmEvent> = {
            let mut guard = self.0.lock().unwrap();
            let inner = &mut *guard;
            let mut fired = Vec::new();
            for rule in inner.persisted.rules.iter().filter(|r| r.enabled) {
                let Some(value) = metric_value(event, rule.metric) else { continue };
                if !should_fire(rule, inner.last_fired.get(&rule.id).copied(), now, value) {
                    continue;
                }
                inner.last_fired.insert(rule.id.clone(), now);
                let alarm = AlarmEvent {
                    id: format!("{}-{:x}", rule.id, rand::random::<u64>()),
                    rule_id: rule.id.clone(),
                    metric: rule.metric,
                    message: describe(rule, value),
                    timestamp: now,
                };
                inner.persisted.unread += 1;
                inner.persisted.history.insert(0, alarm.clone());
                fired.push(alarm);
            }
            inner.persisted.history.truncate(HISTORY_LIMIT);
            if !fired.is_empty() {
                let _ = Self::persist(inner);
            }
            fired
        };
        // solta o lock antes de tocar na notificação/emit, que esperam a main thread
        for alarm in fired {
            let title = format!("Alarme: {}", metric_label(alarm.metric));
            let _ = app.notification().builder().title(title).body(alarm.message.clone()).show();
            let _ = app.emit("relogio", UiEvent::Alarm {
                id: alarm.id,
                rule_id: alarm.rule_id,
                metric: alarm.metric,
                message: alarm.message,
                timestamp: alarm.timestamp,
            });
        }
        if let Some(tray) = app.try_state::<crate::tray::Tray>() {
            tray.set_alert(self.unread() > 0);
        }
    }

    pub fn save_rule(&self, rule: Rule) -> Result<(), String> {
        if rule.interval_minutes == 0 {
            return Err("intervalo deve ser no mínimo 1 minuto".into());
        }
        let mut inner = self.0.lock().unwrap();
        if let Some(existing) = inner.persisted.rules.iter_mut().find(|r| r.id == rule.id) {
            *existing = rule;
        } else {
            inner.persisted.rules.push(rule);
        }
        Self::persist(&mut inner)
    }

    pub fn delete_rule(&self, id: &str) -> Result<(), String> {
        let mut inner = self.0.lock().unwrap();
        inner.persisted.rules.retain(|r| r.id != id);
        Self::persist(&mut inner)
    }

    pub fn mark_read(&self) -> Result<(), String> {
        let mut inner = self.0.lock().unwrap();
        inner.persisted.unread = 0;
        Self::persist(&mut inner)
    }

    pub fn clear_history(&self) -> Result<(), String> {
        let mut inner = self.0.lock().unwrap();
        inner.persisted.history.clear();
        inner.persisted.unread = 0;
        Self::persist(&mut inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::UiEvent;

    fn stats(heart_rate: Option<u32>) -> UiEvent {
        UiEvent::Stats { steps: None, calories: None, heart_rate, standing_hours: None }
    }

    fn day(spo2_avg: Option<u32>, stress_avg: Option<u32>, steps: Option<u32>, calories: Option<u32>) -> UiEvent {
        UiEvent::Day {
            timestamp: 0,
            steps,
            active_calories: None,
            calories,
            standing_hours: None,
            heart_resting: None,
            heart_min: None,
            heart_max: None,
            heart_avg: None,
            stress_avg,
            spo2_avg,
        }
    }

    fn day_with_heart(heart_avg: Option<u32>) -> UiEvent {
        UiEvent::Day {
            timestamp: 0,
            steps: None,
            active_calories: None,
            calories: None,
            standing_hours: None,
            heart_resting: None,
            heart_min: None,
            heart_max: None,
            heart_avg,
            stress_avg: None,
            spo2_avg: None,
        }
    }

    #[test]
    fn labels_and_units_per_metric() {
        assert_eq!(metric_label(Metric::HeartRate), "Batimentos");
        assert_eq!(metric_label(Metric::SpO2), "Oxigenação");
        assert_eq!(metric_label(Metric::Stress), "Estresse");
        assert_eq!(metric_label(Metric::Steps), "Passos");
        assert_eq!(metric_label(Metric::Calories), "Calorias");
        assert_eq!(metric_label(Metric::Sleep), "Sono");
        assert_eq!(metric_label(Metric::Battery), "Bateria");

        assert_eq!(metric_unit(Metric::HeartRate), "bpm");
        assert_eq!(metric_unit(Metric::SpO2), "%");
        assert_eq!(metric_unit(Metric::Battery), "%");
        assert_eq!(metric_unit(Metric::Stress), "");
        assert_eq!(metric_unit(Metric::Steps), "passos");
        assert_eq!(metric_unit(Metric::Calories), "kcal");
        assert_eq!(metric_unit(Metric::Sleep), "min");
    }

    #[test]
    fn heart_rate_reads_live_stats_and_ignores_zero() {
        assert_eq!(metric_value(&stats(Some(76)), Metric::HeartRate), Some(76.0));
        assert_eq!(metric_value(&stats(Some(0)), Metric::HeartRate), None);
        assert_eq!(metric_value(&stats(None), Metric::HeartRate), None);
    }

    #[test]
    fn day_metrics_map_to_their_sources() {
        let d = day(Some(95), Some(40), Some(12_000), Some(500));
        assert_eq!(metric_value(&d, Metric::SpO2), Some(95.0));
        assert_eq!(metric_value(&d, Metric::Stress), Some(40.0));
        assert_eq!(metric_value(&d, Metric::Steps), Some(12_000.0));
        assert_eq!(metric_value(&d, Metric::Calories), Some(500.0));
        assert_eq!(metric_value(&d, Metric::HeartRate), None);
    }

    #[test]
    fn sleep_and_battery_map_to_their_sources() {
        let sleep = UiEvent::Sleep { start: 0, end: 0, total: 364, awake: 0, light: 0, rem: 0, deep: 0, stages: vec![] };
        assert_eq!(metric_value(&sleep, Metric::Sleep), Some(364.0));

        let battery = UiEvent::Battery { level: 63, charging: Some(false) };
        assert_eq!(metric_value(&battery, Metric::Battery), Some(63.0));
    }

    #[test]
    fn spot_spo2_measurement_feeds_the_alarm_only_while_recent() {
        let sample = UiEvent::Spo2 { timestamp: 1_000_000, value: 91 };
        assert_eq!(metric_value(&sample, Metric::SpO2), Some(91.0));
        assert!(!stale(&sample, 1_000_000 + 3600));
        assert!(stale(&sample, 1_000_000 + 25 * 3600));
    }

    #[test]
    fn above_and_below_are_strict() {
        assert!(satisfied(Op::Above, 100.0, 101.0));
        assert!(!satisfied(Op::Above, 100.0, 100.0));
        assert!(satisfied(Op::Below, 100.0, 99.0));
        assert!(!satisfied(Op::Below, 100.0, 100.0));
    }

    #[test]
    fn cooldown_gates_repeat_alerts() {
        assert!(cooldown_elapsed(None, 0, 10));
        assert!(!cooldown_elapsed(Some(0), 59, 1));
        assert!(cooldown_elapsed(Some(0), 60, 1));
    }

    #[test]
    fn should_fire_respects_enabled_threshold_and_cooldown() {
        let rule = Rule { id: "r".into(), metric: Metric::HeartRate, op: Op::Above, threshold: 100.0, interval_minutes: 1, enabled: true };
        assert!(should_fire(&rule, None, 0, 110.0));
        assert!(!should_fire(&rule, None, 0, 90.0));
        assert!(!should_fire(&Rule { enabled: false, ..rule.clone() }, None, 0, 110.0));
        assert!(!should_fire(&rule, Some(0), 30, 110.0));
    }

    #[test]
    fn describe_formats_value_unit_and_direction() {
        let heart = Rule { id: "r".into(), metric: Metric::HeartRate, op: Op::Above, threshold: 100.0, interval_minutes: 10, enabled: true };
        assert_eq!(describe(&heart, 112.0), "Batimentos: 112 bpm (acima de 100 bpm)");

        let spo2 = Rule { metric: Metric::SpO2, op: Op::Below, threshold: 95.0, ..heart.clone() };
        assert_eq!(describe(&spo2, 90.0), "Oxigenação: 90% (abaixo de 95%)");
    }

    #[test]
    fn serde_round_trip_preserves_rules_and_history() {
        let persisted = Persisted {
            rules: vec![Rule { id: "r1".into(), metric: Metric::HeartRate, op: Op::Above, threshold: 100.0, interval_minutes: 10, enabled: true }],
            history: vec![AlarmEvent { id: "a1".into(), rule_id: "r1".into(), metric: Metric::HeartRate, message: "Batimentos: 112 bpm (acima de 100 bpm)".into(), timestamp: 123 }],
            unread: 2,
        };
        let json = serde_json::to_string(&persisted).unwrap();
        assert!(json.contains("\"ruleId\""));
        assert!(json.contains("\"intervalMinutes\""));
        let back: Persisted = serde_json::from_str(&json).unwrap();
        assert_eq!(back.rules[0].id, "r1");
        assert_eq!(back.rules[0].interval_minutes, 10);
        assert_eq!(back.history[0].rule_id, "r1");
        assert_eq!(back.unread, 2);
    }

    #[test]
    fn load_missing_file_gives_defaults() {
        let path = std::env::temp_dir().join(format!("alarmes-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let alarms = Alarms::load(path);
        let state = alarms.state();
        assert!(state.rules.is_empty());
        assert!(state.history.is_empty());
        assert_eq!(state.unread, 0);
    }

    #[test]
    fn heart_rate_also_reads_daily_average() {
        assert_eq!(metric_value(&day_with_heart(Some(110)), Metric::HeartRate), Some(110.0));
        assert_eq!(metric_value(&day_with_heart(Some(0)), Metric::HeartRate), None);
        assert_eq!(metric_value(&day_with_heart(None), Metric::HeartRate), None);
    }

    #[test]
    fn save_rule_rejects_zero_interval() {
        let path = std::env::temp_dir().join(format!("alarmes-test-{}-save.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let alarms = Alarms::load(path);
        let rule = Rule { id: "r".into(), metric: Metric::HeartRate, op: Op::Above, threshold: 100.0, interval_minutes: 0, enabled: true };
        assert!(alarms.save_rule(rule).is_err());
    }
}
