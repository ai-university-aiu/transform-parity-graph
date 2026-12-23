// Import the timestamp parser - Purpose: Read the fixed time override from the environment
use crate::timestamp::timestamp_parse_rfc3339;

// Define a trait called Clock - Purpose: Hide where the current time comes from so tests can fix it
pub trait Clock {
    // Declare a method that returns seconds since 1970 - Purpose: Give every check the same idea of now
    fn now_seconds(&self) -> i64;
}

// Define a record called SystemClock - Purpose: Read the real wall clock in production
pub struct SystemClock;

// Define a record called FixedClock holding one instant - Purpose: Give tests and conformance cases a time that never moves
pub struct FixedClock {
    // Declare the instant - Purpose: Hold the seconds since 1970 to report
    pub seconds: i64,
}

// Implement Clock for SystemClock - Purpose: Make the real clock usable wherever a Clock is expected
impl Clock for SystemClock {
    // Define the method that reads the time - Purpose: Provide now to callers
    fn now_seconds(&self) -> i64 {
        // Conditional block: If TRANSFORM_PARITY_GRAPH_NOW holds a valid timestamp, then use it - Purpose: Let reruns and conformance cases pin the time
        if let Some(seconds) = std::env::var("TRANSFORM_PARITY_GRAPH_NOW").ok().and_then(|text| timestamp_parse_rfc3339(&text)) {
            // Return the pinned seconds - Purpose: Make waiver checks repeatable
            return seconds;
        }
        // Read the system time and return seconds since 1970 - Purpose: Use the real time when nothing is pinned
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|elapsed| elapsed.as_secs() as i64).unwrap_or(0)
    }
}

// Implement Clock for FixedClock - Purpose: Make the fixed clock usable wherever a Clock is expected
impl Clock for FixedClock {
    // Define the method that reads the time - Purpose: Provide the fixed instant to callers
    fn now_seconds(&self) -> i64 {
        // Return the stored seconds - Purpose: Never change
        self.seconds
    }
}
