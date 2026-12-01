//! The search for the last night and an SpO2 measurement, across several connections:
//! how many times each one is tried and when to stop.

/// Connections that may ask for each data.
const TRIES: u32 = 3;
/// Failures in a row that are repeated.
const RETRIES: u32 = 3;

/// Which data: the ones wanted, still missing or still allowed, depending on the use.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wanted {
    pub night: bool,
    pub spo2: bool,
}

/// The file a connection asked for first, the only one the watch tends to answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Requested {
    Night,
    Spot,
    Other,
    Nothing,
}

#[derive(Debug, Default)]
pub struct Collection {
    night_tries: u32,
    spo2_tries: u32,
    failures: u32,
    connections: u32,
}

impl Collection {
    /// The data that may still be asked for.
    pub fn allowed(&self) -> Wanted {
        Wanted { night: self.night_tries < TRIES, spo2: self.spo2_tries < TRIES }
    }

    /// Connections that ended during this search.
    pub fn connections(&self) -> u32 {
        self.connections
    }

    /// Records what a connection did. `false` when it is time to give up.
    pub fn connection_ended(&mut self, requested: Requested, got_file: bool) -> bool {
        self.connections += 1;
        if got_file {
            self.failures = 0;
        }
        match requested {
            Requested::Night => self.night_tries += 1,
            Requested::Spot => self.spo2_tries += 1,
            Requested::Other | Requested::Nothing if !got_file => return self.count_failure(),
            _ => {}
        }
        true
    }

    /// A connection failed. `false` when it should not be repeated.
    pub fn failed(&mut self) -> bool {
        self.connections += 1;
        self.count_failure()
    }

    fn count_failure(&mut self) -> bool {
        self.failures += 1;
        self.failures <= RETRIES
    }
}

/// What to tell the user when the search ends without some of the data.
pub fn notice(missing: Wanted) -> Option<String> {
    let names = match (missing.night, missing.spo2) {
        (true, true) => "o sono e o SpO2",
        (true, false) => "o sono",
        (false, true) => "o SpO2",
        (false, false) => return None,
    };
    Some(format!("Não consegui buscar {names}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: Wanted = Wanted { night: true, spo2: true };

    #[test]
    fn each_data_is_requested_three_times_at_most() {
        let mut collection = Collection::default();
        for tries in 1..=3 {
            assert!(collection.allowed().night, "tentativa {tries}");
            collection.connection_ended(Requested::Night, false);
        }
        assert_eq!(collection.allowed(), Wanted { night: false, spo2: true });
        for _ in 0..3 {
            collection.connection_ended(Requested::Spot, true);
        }
        assert_eq!(collection.allowed(), Wanted { night: false, spo2: false });
        assert_eq!(collection.connections(), 6);
    }

    #[test]
    fn a_failure_is_repeated_three_times_and_a_file_starts_the_count_over() {
        let mut collection = Collection::default();
        assert_eq!([(); 4].map(|_| collection.failed()), [true, true, true, false]);
        collection.connection_ended(Requested::Other, true);
        assert!(collection.failed());
    }

    /// Neither sleep nor SpO2 was tried: without this the search would never end.
    #[test]
    fn a_silent_connection_that_tried_neither_counts_as_a_failure() {
        for requested in [Requested::Other, Requested::Nothing] {
            let mut collection = Collection::default();
            assert_eq!([(); 4].map(|_| collection.connection_ended(requested, false)), [true, true, true, false]);
        }
        // a try for one of the data is already counted there
        let mut collection = Collection::default();
        assert!((0..9).all(|_| collection.connection_ended(Requested::Night, false)));
    }

    #[test]
    fn tells_what_could_not_be_fetched() {
        assert_eq!(notice(Wanted { night: false, spo2: false }), None);
        assert_eq!(notice(BOTH).unwrap(), "Não consegui buscar o sono e o SpO2.");
        assert_eq!(notice(Wanted { night: true, spo2: false }).unwrap(), "Não consegui buscar o sono.");
        assert_eq!(notice(Wanted { night: false, spo2: true }).unwrap(), "Não consegui buscar o SpO2.");
    }
}
