//! The cost dimensions Burnrate tracks.

use crate::model::Measurement;

/// A measurable cost dimension of a scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Metric {
    Cpu,
    Mem,
    ReadEntries,
    WriteEntries,
    ReadBytes,
    WriteBytes,
    EventsBytes,
    TxSize,
    Fee,
    Rent,
}

impl Metric {
    /// All metrics in display order.
    pub const ALL: [Metric; 10] = [
        Metric::Cpu,
        Metric::Mem,
        Metric::ReadEntries,
        Metric::WriteEntries,
        Metric::ReadBytes,
        Metric::WriteBytes,
        Metric::EventsBytes,
        Metric::TxSize,
        Metric::Fee,
        Metric::Rent,
    ];

    /// The name used in threshold expressions and output.
    pub fn name(self) -> &'static str {
        match self {
            Metric::Cpu => "cpu",
            Metric::Mem => "mem",
            Metric::ReadEntries => "read_entries",
            Metric::WriteEntries => "write_entries",
            Metric::ReadBytes => "read_bytes",
            Metric::WriteBytes => "write_bytes",
            Metric::EventsBytes => "events_bytes",
            Metric::TxSize => "tx_size",
            Metric::Fee => "fee",
            Metric::Rent => "rent",
        }
    }

    /// Parses a metric name (case-insensitive).
    pub fn parse(s: &str) -> Option<Metric> {
        let s = s.trim().to_ascii_lowercase();
        Metric::ALL.into_iter().find(|m| m.name() == s)
    }

    /// Reads this metric from a measurement; `None` when it was not recorded.
    pub fn value(self, m: &Measurement) -> Option<i128> {
        match self {
            Metric::Cpu => Some(m.cpu_insns as i128),
            Metric::Mem => Some(m.mem_bytes as i128),
            Metric::ReadEntries => Some(m.read_entries as i128),
            Metric::WriteEntries => Some(m.write_entries as i128),
            Metric::ReadBytes => Some(m.read_bytes as i128),
            Metric::WriteBytes => Some(m.write_bytes as i128),
            Metric::EventsBytes => Some(m.events_bytes as i128),
            Metric::TxSize => m.tx_size.map(|v| v as i128),
            Metric::Fee => m.resource_fee.map(|v| v as i128),
            Metric::Rent => m.rent_fee.map(|v| v as i128),
        }
    }
}

impl serde::Serialize for Metric {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.name())
    }
}

impl<'de> serde::Deserialize<'de> for Metric {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Metric::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("unknown metric '{s}'")))
    }
}
