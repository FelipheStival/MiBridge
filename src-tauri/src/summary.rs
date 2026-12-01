//! What the menu bar shows about the watch. Pure state, without any UI.

const LOW_BATTERY: u32 = 20;

#[derive(Default)]
pub struct Summary {
    name: Option<String>,
    status: &'static str,
    battery: Option<(u32, Option<bool>)>,
    heart: Option<u32>,
    /// (summary time, steps)
    day: Option<(u32, u32)>,
    /// (night start, minutes asleep)
    night: Option<(u32, u32)>,
    warned: bool,
}

impl Summary {
    pub fn set_name(&mut self, name: &str) {
        // drop the four characters that identify the unit ("... Lite 1234")
        let model = match name.rsplit_once(' ') {
            Some((model, unit)) if unit.len() == 4 && unit.chars().all(|c| c.is_ascii_hexdigit()) => model,
            _ => name,
        };
        self.name = Some(model.to_string());
    }

    pub fn set_status(&mut self, status: &'static str) {
        if status == "connecting" {
            // readings from a previous connection would look current
            self.battery = None;
            self.heart = None;
        }
        self.status = status;
    }

    /// Returns whether the low battery warning is due now.
    pub fn set_battery(&mut self, level: u32, charging: Option<bool>) -> bool {
        let charging = charging.or(self.battery.and_then(|(_, c)| c));
        self.battery = Some((level, charging));
        if level > LOW_BATTERY || charging == Some(true) {
            self.warned = false;
            return false;
        }
        !std::mem::replace(&mut self.warned, true)
    }

    pub fn set_heart(&mut self, bpm: u32) {
        if bpm > 0 {
            self.heart = Some(bpm);
        }
    }

    pub fn set_day(&mut self, time: u32, steps: u32) {
        if self.day.is_none_or(|(known, _)| time >= known) {
            self.day = Some((time, steps));
        }
    }

    pub fn set_night(&mut self, start: u32, minutes: u32) {
        if self.night.is_none_or(|(known, total)| start > known || (start == known && minutes > total)) {
            self.night = Some((start, minutes));
        }
    }

    pub fn connected(&self) -> bool {
        self.status == "authenticated"
    }

    pub fn busy(&self) -> bool {
        !matches!(self.status, "" | "disconnected" | "authenticated")
    }

    /// Header, battery, heart rate, steps and sleep.
    pub fn lines(&self) -> [String; 5] {
        let state = if self.connected() {
            "Conectado"
        } else if self.busy() {
            "Conectando..."
        } else {
            "Desconectado"
        };
        let or_dash = |value: Option<String>| value.unwrap_or_else(|| "—".into());
        let battery = self.battery.map(|(level, charging)| {
            let note = if charging == Some(true) { " (carregando)" } else { "" };
            format!("{level}%{note}")
        });
        [
            format!("{} · {state}", self.name.as_deref().unwrap_or("Nenhum relógio")),
            format!("Bateria: {}", or_dash(battery)),
            format!("Batimentos: {}", or_dash(self.heart.map(|bpm| format!("{bpm} bpm")))),
            format!("Passos: {}", or_dash(self.day.map(|(_, steps)| thousands(steps)))),
            format!("Sono: {}", or_dash(self.night.map(|(_, m)| format!("{}h{:02}", m / 60, m % 60)))),
        ]
    }
}

/// 1137 -> "1.137".
fn thousands(number: u32) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connected() -> Summary {
        let mut s = Summary::default();
        s.set_name("Redmi Watch 5 Lite 1234");
        s.set_status("authenticated");
        s
    }

    #[test]
    fn a_zero_heart_rate_means_no_reading() {
        let mut s = connected();
        s.set_heart(76);
        s.set_heart(0);
        assert_eq!(s.lines()[2], "Batimentos: 76 bpm");
    }

    #[test]
    fn menu_lines_describe_the_watch() {
        let mut s = connected();
        s.set_battery(63, Some(true));
        s.set_heart(76);
        s.set_day(200, 1_137);
        s.set_day(100, 9); // an older day does not replace the newest
        s.set_night(50, 364);
        s.set_night(50, 30); // nor does a partial copy of the same night
        assert_eq!(
            s.lines(),
            [
                "Redmi Watch 5 Lite · Conectado",
                "Bateria: 63% (carregando)",
                "Batimentos: 76 bpm",
                "Passos: 1.137",
                "Sono: 6h04",
            ]
        );
    }

    #[test]
    fn an_empty_summary_has_placeholders() {
        let s = Summary::default();
        assert_eq!(s.lines(), ["Nenhum relógio · Desconectado", "Bateria: —", "Batimentos: —", "Passos: —", "Sono: —"]);
        assert!(!s.connected() && !s.busy());
    }

    #[test]
    fn a_new_connection_drops_live_readings_and_keeps_history() {
        let mut s = connected();
        s.set_battery(63, None);
        s.set_heart(76);
        s.set_day(200, 10);
        s.set_status("connecting");
        assert!(s.busy() && !s.connected());
        assert_eq!(s.lines()[1..4], ["Bateria: —", "Batimentos: —", "Passos: 10"]);
    }

    #[test]
    fn warns_once_per_discharge() {
        let mut s = connected();
        assert!(!s.set_battery(21, Some(false)));
        assert!(s.set_battery(20, Some(false)));
        assert!(!s.set_battery(18, None));
        // reconnecting does not repeat the warning
        s.set_status("connecting");
        assert!(!s.set_battery(18, Some(false)));
        // charging arms it again
        assert!(!s.set_battery(19, Some(true)));
        assert!(s.set_battery(19, Some(false)));
    }
}
