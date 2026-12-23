// Import serde derive traits - Purpose: Write audit entries as JSON
use serde::{Deserialize, Serialize};
// Import the waiver record - Purpose: Read each waiver
use crate::data_model::Waiver;
// Import the report records - Purpose: Build findings
use crate::report_model::{report_model_new_finding, Finding, Rule, Severity};
// Import the timestamp parser - Purpose: Read expiry dates
use crate::timestamp::timestamp_parse_rfc3339;

// Derive traits for the waiver state - Purpose: Allow copying and comparing
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Define the states a waiver can be in - Purpose: Say whether a waiver may be honored
pub enum WaiverState {
    // Declare valid - Purpose: The waiver may be honored
    Valid,
    // Declare incomplete - Purpose: The waiver lacks an owner, reason, date, or nodes and is ignored
    Incomplete,
    // Declare expired - Purpose: The waiver has ended and is void
    Expired,
    // Declare too long - Purpose: The waiver ends later than the maximum lifetime and is ignored
    TooLong,
}

// Derive traits for the audit entry - Purpose: Allow cloning and JSON conversion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// Define one line of the waiver audit - Purpose: Tell a person which waiver ends when
pub struct AuditEntry {
    // Declare the waiver identifier - Purpose: Name the waiver
    pub waiver_identifier: String,
    // Declare the expiry - Purpose: Show the end date
    pub expires_at: String,
    // Declare the days remaining - Purpose: Show how long is left, negative once expired
    pub days_remaining: i64,
    // Declare the expired flag - Purpose: Say whether the waiver has already ended
    pub expired: bool,
}

// Define a record called WaiverReview - Purpose: Return the findings about waivers together with the waivers that may be honored
pub struct WaiverReview {
    // Declare the findings - Purpose: List waiver problems
    pub findings: Vec<Finding>,
    // Declare the valid waivers - Purpose: List the waivers that may cover duplicates
    pub valid: Vec<Waiver>,
}

// Define a function called waiver_registry_classify with the waiver, now, and maximum days - Purpose: Decide whether one waiver may be honored
pub fn waiver_registry_classify(waiver: &Waiver, now_seconds: i64, maximum_days: u64) -> WaiverState {
    // Parse the expiry and store in expires - Purpose: Read the end date
    let expires: Option<i64> = timestamp_parse_rfc3339(&waiver.expires_at);
    // Decide whether anything required is missing and store in incomplete - Purpose: A waiver needs an owner, a reason, a kind, two nodes, and a readable date
    let incomplete: bool = waiver.owner.trim().is_empty() || waiver.reason.trim().is_empty() || waiver.kind != "allow_duplicate" || waiver.first_node_identifier.is_empty() || waiver.second_node_identifier.is_empty() || expires.is_none();
    // Conditional block: If the waiver is incomplete, then say so - Purpose: Ignore waivers that do not name an owner and an end
    if incomplete {
        // Return incomplete - Purpose: Report the state
        return WaiverState::Incomplete;
    }
    // Read the end date and store in end - Purpose: Unwrap the checked date
    let end: i64 = expires.unwrap_or(0);
    // Conditional block: If the waiver ends now or earlier, then it is expired - Purpose: An expired waiver is void
    if end <= now_seconds {
        // Return expired - Purpose: Report the state
        return WaiverState::Expired;
    }
    // Conditional block: If the end is further away than the maximum, then it is too long - Purpose: Stop waivers from becoming permanent
    if end - now_seconds > maximum_days as i64 * 86400 {
        // Return too long - Purpose: Report the state
        return WaiverState::TooLong;
    }
    // Return valid - Purpose: The waiver may be honored
    WaiverState::Valid
}

// Define a function called waiver_registry_covers with the waiver and two node identifiers - Purpose: Tell whether a waiver names a pair in either order
pub fn waiver_registry_covers(waiver: &Waiver, first: &str, second: &str) -> bool {
    // Return true when the pair matches in either order - Purpose: Waivers do not care about order
    (waiver.first_node_identifier == first && waiver.second_node_identifier == second) || (waiver.first_node_identifier == second && waiver.second_node_identifier == first)
}

// Define a function called waiver_registry_review with the waivers, now, and maximum days - Purpose: Turn every waiver problem into a finding and keep the valid waivers
pub fn waiver_registry_review(waivers: &[Waiver], now_seconds: i64, maximum_days: u64) -> WaiverReview {
    // Create the empty findings list and store in findings - Purpose: Collect problems
    let mut findings: Vec<Finding> = Vec::new();
    // Create the empty valid list and store in valid - Purpose: Collect usable waivers
    let mut valid: Vec<Waiver> = Vec::new();
    // Loop block: For each waiver, perform the following operations - Purpose: Classify every waiver once
    for waiver in waivers {
        // Collect the covered nodes and store in nodes - Purpose: Name the nodes in findings
        let nodes: Vec<String> = vec![waiver.first_node_identifier.clone(), waiver.second_node_identifier.clone()];
        // Conditional block: Match the state - Purpose: Choose the finding for each state
        match waiver_registry_classify(waiver, now_seconds, maximum_days) {
            // Keep a valid waiver - Purpose: It may cover duplicates
            WaiverState::Valid => valid.push(waiver.clone()),
            // Report an incomplete waiver as a warning - Purpose: Tell the owner it is ignored
            WaiverState::Incomplete => findings.push(report_model_new_finding(Rule::WaiverIncomplete, Severity::Warning, &format!("waiver {} has no usable owner, reason, kind, node pair, or end date and is ignored", waiver.waiver_identifier), &nodes, "")),
            // Report an expired waiver as an error - Purpose: The duplicate it covered is unverified again
            WaiverState::Expired => findings.push(report_model_new_finding(Rule::ExpiredWaiver, Severity::Error, &format!("waiver {} owned by {} expired at {} and no longer covers the duplicate", waiver.waiver_identifier, waiver.owner, waiver.expires_at), &nodes, "")),
            // Report a too-long waiver as a warning - Purpose: Tell the owner to shorten it
            WaiverState::TooLong => findings.push(report_model_new_finding(Rule::WaiverTooLong, Severity::Warning, &format!("waiver {} ends at {}, later than the {} day maximum, and is ignored", waiver.waiver_identifier, waiver.expires_at, maximum_days), &nodes, "")),
        }
    }
    // Return the review - Purpose: Hand back findings and valid waivers
    WaiverReview { findings, valid }
}

// Define a function called waiver_registry_audit with the waivers, now, and a day window - Purpose: List waivers that end within the window or have already ended
pub fn waiver_registry_audit(waivers: &[Waiver], now_seconds: i64, within_days: u64) -> Vec<AuditEntry> {
    // Create the empty list and store in entries - Purpose: Collect the listed waivers
    let mut entries: Vec<AuditEntry> = Vec::new();
    // Loop block: For each waiver with a readable date, perform the following operations - Purpose: Consider every dated waiver
    for waiver in waivers {
        // Conditional block: If the date is readable, then consider it - Purpose: Unreadable dates are reported by the check instead
        if let Some(end) = timestamp_parse_rfc3339(&waiver.expires_at) {
            // Compute the whole days remaining and store in days_remaining - Purpose: Round toward the past so an ended waiver is never shown as today
            let days_remaining: i64 = (end - now_seconds).div_euclid(86400);
            // Conditional block: If the end is within the window, then list it - Purpose: Show waivers about to expire and ones already gone
            if end - now_seconds <= within_days as i64 * 86400 {
                // Add the entry - Purpose: Record the waiver
                entries.push(AuditEntry { waiver_identifier: waiver.waiver_identifier.clone(), expires_at: waiver.expires_at.clone(), days_remaining, expired: end <= now_seconds });
            }
        }
    }
    // Sort the entries by identifier - Purpose: Give one stable order
    entries.sort_by(|left, right| left.waiver_identifier.cmp(&right.waiver_identifier));
    // Return the entries - Purpose: Hand back the audit
    entries
}
