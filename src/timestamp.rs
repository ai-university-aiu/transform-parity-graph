// Define a function called timestamp_days_from_civil with year, month, and day - Purpose: Convert a calendar date to days since 1970-01-01 without any date library
fn timestamp_days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    // Create a number variable called adjusted_year - Purpose: Treat January and February as months of the previous year so leap days fall at the end
    let adjusted_year: i64 = if month <= 2 { year - 1 } else { year };
    // Create a number variable called era - Purpose: Count which four-hundred-year cycle the date falls in
    let era: i64 = adjusted_year.div_euclid(400);
    // Create a number variable called year_of_era - Purpose: Find the position inside the cycle
    let year_of_era: i64 = adjusted_year - era * 400;
    // Create a number variable called shifted_month - Purpose: Count months from March so the year ends in February
    let shifted_month: i64 = (month + 9) % 12;
    // Create a number variable called day_of_year - Purpose: Count days since the start of the shifted year
    let day_of_year: i64 = (153 * shifted_month + 2) / 5 + day - 1;
    // Create a number variable called day_of_era - Purpose: Count days since the start of the cycle
    let day_of_era: i64 = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    // Return the days since 1970 to the calling function - Purpose: Hand back the day count
    era * 146097 + day_of_era - 719468
}

// Define a function called timestamp_parse_number with the text and a range - Purpose: Read a fixed-width run of digits as a number inside an allowed range
fn timestamp_parse_number(text: &str, minimum: i64, maximum: i64) -> Option<i64> {
    // Conditional block: If the text is empty or holds a non-digit, then fail - Purpose: Reject signs, spaces, and letters
    if text.is_empty() || !text.chars().all(|character| character.is_ascii_digit()) {
        // Return nothing to the calling function - Purpose: Signal a malformed number
        return None;
    }
    // Parse the digits and store in number - Purpose: Convert text to a number
    let number: i64 = text.parse().ok()?;
    // Return the number only if it is in range - Purpose: Reject month thirteen and similar mistakes
    if number >= minimum && number <= maximum { Some(number) } else { None }
}

// Define a function called timestamp_parse_offset with the offset text - Purpose: Convert Z or plus or minus hours and minutes into seconds
fn timestamp_parse_offset(text: &str) -> Option<i64> {
    // Conditional block: If the text is Z or lowercase z, then the offset is zero - Purpose: Support Coordinated Universal Time
    if text == "Z" || text == "z" {
        // Return zero seconds - Purpose: UTC has no shift
        return Some(0);
    }
    // Split off the sign character and store in sign and rest - Purpose: Read the direction of the shift
    let (sign, rest): (i64, &str) = match text.chars().next()? {
        // Treat plus as positive - Purpose: Times east of UTC are ahead
        '+' => (1, &text[1..]),
        // Treat minus as negative - Purpose: Times west of UTC are behind
        '-' => (-1, &text[1..]),
        // Reject any other first character - Purpose: Only signs and Z are legal
        _ => return None,
    };
    // Conditional block: If the rest is not hours colon minutes, then fail - Purpose: Require the five-character form
    if rest.len() != 5 || &rest[2..3] != ":" {
        // Return nothing - Purpose: Signal a malformed offset
        return None;
    }
    // Read the hours and store in hours - Purpose: Convert the first two digits
    let hours: i64 = timestamp_parse_number(&rest[0..2], 0, 23)?;
    // Read the minutes and store in minutes - Purpose: Convert the last two digits
    let minutes: i64 = timestamp_parse_number(&rest[3..5], 0, 59)?;
    // Return the shift in seconds - Purpose: Hand back the offset
    Some(sign * (hours * 3600 + minutes * 60))
}

// Define a function called timestamp_parse_rfc3339 with parameter text - Purpose: Turn an RFC 3339 timestamp into seconds since 1970-01-01 UTC, or nothing when malformed
pub fn timestamp_parse_rfc3339(text: &str) -> Option<i64> {
    // Conditional block: If the text is too short or not ASCII, then fail - Purpose: Protect the slicing below from panics
    if text.len() < 20 || !text.is_ascii() {
        // Return nothing - Purpose: Signal a malformed timestamp
        return None;
    }
    // Check the separators and store the result in separators_ok - Purpose: Require dashes, the letter T, and colons in the right places
    let separators_ok: bool = &text[4..5] == "-" && &text[7..8] == "-" && (&text[10..11] == "T" || &text[10..11] == "t") && &text[13..14] == ":" && &text[16..17] == ":";
    // Conditional block: If the separators are wrong, then fail - Purpose: Reject other date formats
    if !separators_ok {
        // Return nothing - Purpose: Signal a malformed timestamp
        return None;
    }
    // Read the year, month, and day and store in date_parts - Purpose: Convert the date digits
    let date_parts: (i64, i64, i64) = (timestamp_parse_number(&text[0..4], 0, 9999)?, timestamp_parse_number(&text[5..7], 1, 12)?, timestamp_parse_number(&text[8..10], 1, 31)?);
    // Read the hour, minute, and second and store in time_parts - Purpose: Convert the time digits, allowing second sixty for leap seconds
    let time_parts: (i64, i64, i64) = (timestamp_parse_number(&text[11..13], 0, 23)?, timestamp_parse_number(&text[14..16], 0, 59)?, timestamp_parse_number(&text[17..19], 0, 60)?);
    // Create a text variable called remainder holding the text after the seconds - Purpose: Find the optional fraction and the offset
    let mut remainder: &str = &text[19..];
    // Conditional block: If a fraction follows, then skip its digits - Purpose: Ignore fractions of a second
    if remainder.starts_with('.') {
        // Find where the digits end and store in digit_end - Purpose: Locate the offset
        let digit_end: usize = remainder[1..].find(|character: char| !character.is_ascii_digit()).map(|position| position + 1).unwrap_or(remainder.len());
        // Set remainder to the text after the fraction - Purpose: Leave only the offset
        remainder = &remainder[digit_end..];
    }
    // Read the offset and store in offset_seconds - Purpose: Convert the zone to seconds
    let offset_seconds: i64 = timestamp_parse_offset(remainder)?;
    // Compute the day count and store in days - Purpose: Convert the calendar date
    let days: i64 = timestamp_days_from_civil(date_parts.0, date_parts.1, date_parts.2);
    // Return the seconds since 1970 in UTC - Purpose: Hand back the instant
    Some(days * 86400 + time_parts.0 * 3600 + time_parts.1 * 60 + time_parts.2 - offset_seconds)
}
