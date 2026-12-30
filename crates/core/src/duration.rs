//! 时长解析与格式化辅助工具。

use crate::Locale;

/// Format Linux uptime output compactly, including values from older cached snapshots.
///
/// # 参数
/// - `raw` (`&str`)
/// - `locale` (`Locale`)
///
/// # 返回
/// - `String`
pub fn format_uptime(raw: &str, locale: Locale) -> String {
    let text = raw.trim().strip_prefix("up ").unwrap_or(raw.trim());
    let tokens: Vec<_> = text.split(|c: char| c == ',' || c.is_whitespace()).filter(|s| !s.is_empty()).collect();
    let mut minutes = 0u64;
    let mut matched = false;
    for pair in tokens.windows(2) {
        let Ok(value) = pair[0].parse::<u64>() else { continue };
        let factor = match pair[1] {
            "week" | "weeks" => 7 * 24 * 60,
            "day" | "days" => 24 * 60,
            "hour" | "hours" => 60,
            "minute" | "minutes" | "min" | "mins" => 1,
            _ => continue,
        };
        minutes = minutes.saturating_add(value.saturating_mul(factor));
        matched = true;
    }
    if !matched { return if text.is_empty() { "—".into() } else { text.into() }; }
    let days = minutes / 1440;
    let hours = minutes % 1440 / 60;
    let mins = minutes % 60;
    let units = if locale == Locale::ZhCn { ["天", "小时", "分"] } else { ["d", "h", "m"] };
    let mut parts = Vec::new();
    for (value, unit) in [(days, units[0]), (hours, units[1]), (mins, units[2])] {
        if value > 0 { parts.push(format!("{value}{unit}")); }
    }
    if parts.is_empty() { format!("0{}", units[2]) } else { parts.join(" ") }
}

/// 将 `/proc/uptime` 浮点秒数格式化为标准英文 `up X days, Y hours, Z minutes` 字符串（可继续交给 [`format_uptime`] 本地化）。
pub fn format_uptime_seconds(secs_f: f64) -> String {
    let total_mins = (secs_f.max(0.0) as u64) / 60;
    let weeks = total_mins / (60 * 24 * 7);
    let rem = total_mins % (60 * 24 * 7);
    let days = rem / (60 * 24);
    let rem = rem % (60 * 24);
    let hours = rem / 60;
    let mins = rem % 60;

    let mut parts = Vec::new();
    if weeks > 0 {
        parts.push(format!("{weeks} {}", if weeks == 1 { "week" } else { "weeks" }));
    }
    if days > 0 {
        parts.push(format!("{days} {}", if days == 1 { "day" } else { "days" }));
    }
    if hours > 0 {
        parts.push(format!("{hours} {}", if hours == 1 { "hour" } else { "hours" }));
    }
    if mins > 0 || parts.is_empty() {
        parts.push(format!("{mins} {}", if mins == 1 { "minute" } else { "minutes" }));
    }
    format!("up {}", parts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_cached_uptime_in_both_languages() {
        assert_eq!(format_uptime("up 8 weeks, 4 days, 7 hours, 34 minutes", Locale::ZhCn), "60天 7小时 34分");
        assert_eq!(format_uptime("up 3 weeks, 6 days, 22 hours, 57 minutes", Locale::En), "27d 22h 57m");
        assert_eq!(format_uptime("up 1 minute", Locale::ZhCn), "1分");
        assert_eq!(format_uptime("up 0 minutes", Locale::ZhCn), "0分");
        assert_eq!(format_uptime("—", Locale::En), "—");
        assert_eq!(format_uptime("", Locale::ZhCn), "—");
    }
}
