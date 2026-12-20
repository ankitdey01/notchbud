// user.rs — greeting helpers for the island.
//
// An API key carries no account name, so the greeting shows the day part
// alone. This module keeps only the greeting math that formats it.

/// Local hour in 0..=23 via the OS clock (no extra deps, respects the user's
/// time zone and DST — the greeting follows "their" morning/evening).
pub fn local_hour() -> u32 {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    (t.wHour as u32) % 24
}

/// Pure greeting picker (injected hour -> unit-testable). Boundaries match the
/// everyday sense: 5–11 morning, 12–16 afternoon, 17–21 evening, else night.
pub fn greeting_for_hour(hour: u32, name: &str) -> String {
    let h = hour % 24;
    let part = if (5..12).contains(&h) {
        "Good Morning"
    } else if (12..17).contains(&h) {
        "Good Afternoon"
    } else if (17..22).contains(&h) {
        "Good Evening"
    } else {
        "Sleep Already"
    };
    if name.is_empty() {
        part.to_string()
    } else {
        format!("{part}, {name}")
    }
}

/// Greeting for right now: "Good Evening, Alex" at 7pm, etc. An empty name
/// greets without one ("Good Evening") so signed-in accounts without a name
/// claim still read naturally.
pub fn greeting_now(name: &str) -> String {
    greeting_for_hour(local_hour(), name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_boundaries() {
        assert_eq!(greeting_for_hour(4, "Alex"), "Sleep Already, Alex");
        assert_eq!(greeting_for_hour(5, "Alex"), "Good Morning, Alex");
        assert_eq!(greeting_for_hour(11, "Alex"), "Good Morning, Alex");
        assert_eq!(greeting_for_hour(12, "Alex"), "Good Afternoon, Alex");
        assert_eq!(greeting_for_hour(16, "Alex"), "Good Afternoon, Alex");
        assert_eq!(greeting_for_hour(17, "Alex"), "Good Evening, Alex");
        assert_eq!(greeting_for_hour(19, "Alex"), "Good Evening, Alex");
        assert_eq!(greeting_for_hour(21, "Alex"), "Good Evening, Alex");
        assert_eq!(greeting_for_hour(22, "Alex"), "Sleep Already, Alex");
        assert_eq!(greeting_for_hour(0, "Alex"), "Sleep Already, Alex");
    }

    #[test]
    fn greeting_keeps_name_as_is() {
        // No title-casing: names pass through untouched.
        assert_eq!(
            greeting_for_hour(19, "alex kumar"),
            "Good Evening, alex kumar"
        );
        assert_eq!(greeting_for_hour(9, ""), "Good Morning");
        assert_eq!(
            greeting_for_hour(19, "José-O'Brien Jr."),
            "Good Evening, José-O'Brien Jr."
        );
        assert_eq!(greeting_for_hour(19, "McDonald"), "Good Evening, McDonald");
        assert_eq!(
            greeting_for_hour(19, "anne-marie"),
            "Good Evening, anne-marie"
        );
        assert_eq!(greeting_for_hour(19, "o'brien"), "Good Evening, o'brien");
    }
}
