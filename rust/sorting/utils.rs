use core::fmt;

#[derive(Debug)]
pub enum TimeUnit {
    Second,
    Millisecond,
    Microsecond,
    Nanosecond,
    Picosecond,
}

impl TimeUnit {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Second => "s",
            Self::Millisecond => "ms",
            Self::Microsecond => "us",
            Self::Nanosecond => "ns",
            Self::Picosecond => "ps",
        }
    }
}

impl fmt::Display for TimeUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.as_str())
    }
}

pub fn fmt_time(time_s: f64) -> (f64, TimeUnit) {
    if time_s >= 1.0 {
        (time_s, TimeUnit::Second)
    } else if time_s >= 1e-3 {
        (time_s * 1e3, TimeUnit::Millisecond)
    } else if time_s >= 1e-6 {
        (time_s * 1e6, TimeUnit::Microsecond)
    } else if time_s >= 1e-9 {
        (time_s * 1e9, TimeUnit::Nanosecond)
    } else {
        (time_s * 1e12, TimeUnit::Picosecond)
    }
}
