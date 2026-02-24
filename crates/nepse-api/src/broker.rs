/// Broker configuration for TMS (Trading Management System).
///
/// Each broker has a unique number used to construct
/// broker-specific URLs on nepsetms.com.np.

/// A TMS broker with its identifying information.
#[derive(Debug, Clone)]
pub struct Broker {
    /// Broker number (e.g. 26 for Asian Securities)
    pub number: u32,
    /// Human-readable broker name
    pub name: &'static str,
}

impl Broker {
    /// Base URL for this broker's TMS instance.
    ///
    /// Example: `https://tms26.nepsetms.com.np`
    pub fn base_url(&self) -> String {
        format!("https://tms{}.nepsetms.com.np", self.number)
    }

    /// Full URL for the TMS API root.
    ///
    /// Example: `https://tms26.nepsetms.com.np/tmsapi`
    pub fn api_url(&self) -> String {
        format!("{}/tmsapi", self.base_url())
    }
}

/// Known brokers registry.
static BROKERS: &[Broker] = &[Broker {
    number: 26,
    name: "Asian Securities",
}];

/// Look up a broker by its TMS identifier (e.g. "tms26").
///
/// The identifier is case-insensitive and must start with "tms"
/// followed by the broker number.
pub fn get_broker(identifier: &str) -> Option<&'static Broker> {
    let id = identifier.to_lowercase();
    let number_str = id.strip_prefix("tms")?;
    let number: u32 = number_str.parse().ok()?;
    BROKERS.iter().find(|b| b.number == number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_broker_tms26() {
        let broker = get_broker("tms26").unwrap();
        assert_eq!(broker.number, 26);
        assert_eq!(broker.name, "Asian Securities");
    }

    #[test]
    fn test_get_broker_case_insensitive() {
        let broker = get_broker("TMS26").unwrap();
        assert_eq!(broker.number, 26);
    }

    #[test]
    fn test_get_broker_unknown() {
        assert!(get_broker("tms999").is_none());
    }

    #[test]
    fn test_broker_base_url() {
        let broker = get_broker("tms26").unwrap();
        assert_eq!(broker.base_url(), "https://tms26.nepsetms.com.np");
    }
}
