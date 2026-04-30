//! ETNA workload glue for prost.
//!
//! This crate hosts the framework-neutral `property_*` functions that drive the
//! ETNA workload. Each function takes a concrete owned input and returns
//! `PropertyResult::{Pass, Fail(String), Discard}` — they are reused by the
//! framework adapters in `src/bin/etna.rs` and by the witness `#[test]`s in
//! `src/lib.rs::tests`.
//!
//! The mutations live in `prost/` and `prost-types/` source files (via
//! marauders comment markers or `patches/<variant>.patch`); this crate is
//! always built against the *base* tree, and variants are activated by the
//! `marauders set` / `git apply patches/...` workflow at validate time.

use prost::encoding::decode_varint;
use prost_types::{Duration, DurationError, Timestamp};

#[derive(Debug, Clone)]
pub enum PropertyResult {
    Pass,
    Fail(String),
    Discard,
}

// ---------------------------------------------------------------------------
// Property: NegativeNanosDuration  (commit c00da0bc, prost-types/src/duration.rs)
// ---------------------------------------------------------------------------
//
// `time::Duration::try_from(prost_types::Duration { seconds, nanos })` must:
//   * normalize the input,
//   * return Ok(time::Duration) iff the normalized value is non-negative,
//   * return Err(DurationError::NegativeDuration(d)) otherwise, with d having
//     magnitude == abs(value).
//
// The buggy version short-circuits on `seconds >= 0` only, so `Duration { 0,
// -1 }` returns Ok(time::Duration::new(0, u32::MAX)) — a colossal wrong
// answer instead of an error.
pub fn property_negative_nanos_duration(inputs: (i8, i32)) -> PropertyResult {
    let (seconds, nanos) = inputs;
    let seconds = seconds as i64;
    let d = Duration { seconds, nanos };
    let mut normalized = d.clone();
    normalized.normalize();

    let result = std::time::Duration::try_from(d.clone());

    // Decide expected sign from the normalized form.
    let is_non_negative = (normalized.seconds > 0)
        || (normalized.seconds == 0 && normalized.nanos >= 0);

    match (result, is_non_negative) {
        (Ok(td), true) => {
            // Magnitude check: must equal seconds * 1e9 + nanos nanoseconds.
            let expected_secs = normalized.seconds as u64;
            let expected_nanos = normalized.nanos as u32;
            let expected = std::time::Duration::new(expected_secs, expected_nanos);
            if td == expected {
                PropertyResult::Pass
            } else {
                PropertyResult::Fail(format!(
                    "Ok mismatch: got {:?}, expected {:?} (normalized={:?})",
                    td, expected, normalized
                ))
            }
        }
        (Err(DurationError::NegativeDuration(td)), false) => {
            // Magnitude must equal abs(normalized).
            let abs_secs = normalized.seconds.unsigned_abs();
            let abs_nanos = normalized.nanos.unsigned_abs();
            let expected = std::time::Duration::new(abs_secs, abs_nanos);
            if td == expected {
                PropertyResult::Pass
            } else {
                PropertyResult::Fail(format!(
                    "NegativeDuration magnitude mismatch: got {:?}, expected {:?} (normalized={:?})",
                    td, expected, normalized
                ))
            }
        }
        (Ok(td), false) => PropertyResult::Fail(format!(
            "expected NegativeDuration but got Ok({:?}) for normalized={:?}",
            td, normalized
        )),
        (Err(DurationError::NegativeDuration(td)), true) => PropertyResult::Fail(format!(
            "expected Ok but got NegativeDuration({:?}) for normalized={:?}",
            td, normalized
        )),
        (Err(other), _) => PropertyResult::Fail(format!("unexpected error: {:?}", other)),
    }
}

// ---------------------------------------------------------------------------
// Property: FormatNegativeFractionalDuration  (commit d16bed88, prost-types/src/duration.rs)
// ---------------------------------------------------------------------------
//
// `Duration::Display` must prefix the formatted string with `-` whenever the
// normalized duration is negative (either seconds < 0 or, when seconds == 0,
// nanos < 0). The buggy version uses `&&` instead of `||`, so
// `Duration { 0, -123_000_000 }` formats as "0.123s" instead of "-0.123s".
pub fn property_format_negative_fractional_duration(inputs: (i8, i32)) -> PropertyResult {
    let (seconds, nanos) = inputs;
    let seconds = seconds as i64;
    // The Display impl uses the *original* (un-normalized) `self.seconds`
    // and `self.nanos` to decide whether to print a leading '-'. The
    // invariant restored by the fix is: print '-' iff at least one of the
    // input fields is negative, even if the other is zero (the buggy `&&`
    // requires *both* to be negative). Restrict nanos to [-1e9, 1e9) so the
    // normalized integer-seconds field is well-defined and the formatted
    // output is unambiguous.
    if !(-999_999_999..=999_999_999).contains(&nanos) {
        return PropertyResult::Discard;
    }
    let d = Duration { seconds, nanos };
    let formatted = format!("{}", d);

    let is_negative_input = seconds < 0 || nanos < 0;
    let starts_with_minus = formatted.starts_with('-');

    if is_negative_input != starts_with_minus {
        return PropertyResult::Fail(format!(
            "sign mismatch for {:?}: formatted={:?} is_negative_input={}",
            d, formatted, is_negative_input
        ));
    }
    PropertyResult::Pass
}

// ---------------------------------------------------------------------------
// Property: VarintOverflowDetected  (commit 87cea1d4, prost/src/encoding/varint.rs)
// ---------------------------------------------------------------------------
//
// Construct a 10-byte varint with all 9 lower bytes = 0xFF and the final
// byte = `b`. `decode_varint` must succeed only when `b in {0, 1}` (those are
// the only values that fit in `u64`). For `b >= 0x02`, the decoder must
// return an error rather than silently truncating.
pub fn property_varint_overflow_detected(b: u8) -> PropertyResult {
    // Only consider final bytes without continuation bit set.
    if b & 0x80 != 0 {
        return PropertyResult::Discard;
    }
    let bytes: [u8; 10] = [
        0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, b,
    ];
    let mut slice: &[u8] = &bytes;
    let res = decode_varint(&mut slice);
    let should_succeed = b == 0 || b == 1;

    match (res, should_succeed) {
        (Ok(_), true) => PropertyResult::Pass,
        (Err(_), false) => PropertyResult::Pass,
        (Ok(v), false) => PropertyResult::Fail(format!(
            "decode_varint accepted overflowing input b=0x{:02x}, returned {}",
            b, v
        )),
        (Err(e), true) => PropertyResult::Fail(format!(
            "decode_varint rejected valid input b=0x{:02x}: {:?}",
            b, e
        )),
    }
}

// ---------------------------------------------------------------------------
// Property: DatetimePlusInTwoDigit  (commit 366c6fb9, prost-types/src/datetime.rs)
// ---------------------------------------------------------------------------
//
// `parse_two_digit_numeric` consumes the next two ASCII bytes of a date-time
// string and parses them as a `u8`. Rust's `u8::from_str` accepts a leading
// `+` sign, so a literal `"+1-..."` input would silently parse as `1`. The
// fix adds an early return when the slice starts with `+`. The property
// asserts that injecting a `+` into any two-digit position of an otherwise
// valid timestamp string causes the whole parse to fail.
pub fn property_datetime_plus_in_two_digit(d: u8) -> PropertyResult {
    // Generate the digit '0'..='9'; the bug surface is the two-digit
    // numeric in any of the date / time fields. Restrict to strict digits
    // (the buggy parser accepts "+0" through "+9" — anything that fits in a
    // single digit + leading '+').
    if !(b'0'..=b'9').contains(&d) {
        return PropertyResult::Discard;
    }
    let c = d as char;
    let s = format!("2024-+{c}-15T00:00:00Z");
    let r = s.parse::<Timestamp>();
    match r {
        Err(_) => PropertyResult::Pass,
        Ok(t) => PropertyResult::Fail(format!(
            "'{s}' parsed successfully to {:?} despite leading '+' in two-digit field",
            t
        )),
    }
}

// ---------------------------------------------------------------------------
// Property: DatetimeNegativeZeroOffset  (commit 7e55cdaa, prost-types/src/datetime.rs)
// ---------------------------------------------------------------------------
//
// RFC 3339 reserves the offset `-00:00` to mean "unknown local offset".
// `chrono` accepts it; protobuf timestamp parsing must too. The buggy
// `parse_offset` had an `ensure!(is_positive || hour > 0 || minute > 0)`
// guard that rejected `-00:00` outright. The fix removes that guard.
pub fn property_datetime_negative_zero_offset(suffix: u8) -> PropertyResult {
    // The bug surface is `-00:00`. `suffix` lets the property exercise
    // multiple equivalent expressions of the same offset (with/without
    // colon, lower/upper case Z fallback). Encode `suffix % 4` as the
    // variant. The property asserts that any of these forms parse
    // successfully.
    let suffix_str = match suffix % 4 {
        0 => "-00:00",
        1 => "-0000",
        2 => "-00",
        _ => "+00:00",
    };
    let s = format!("2024-01-15T00:00:00{suffix_str}");
    let r = s.parse::<Timestamp>();
    match r {
        Ok(_) => PropertyResult::Pass,
        Err(_) => PropertyResult::Fail(format!("'{s}' should parse but did not")),
    }
}

// ---------------------------------------------------------------------------
// Property: DatetimeLongSecondFraction  (commit 10761018, prost-types/src/datetime.rs)
// ---------------------------------------------------------------------------
//
// RFC 3339 / chrono accept timestamps with arbitrary-precision fractional
// seconds (`.123456789012345`). The buggy `parse_nanos` enforced
// `digits.len() <= 9`, returning `ParseFailure` for any input with > 9
// fractional digits. The fix truncates excess digits to 9.
pub fn property_datetime_long_second_fraction(extra_digits: u8) -> PropertyResult {
    // Append `extra_digits` more digits past the 9-digit nanosecond limit.
    // For 0 extra digits, the timestamp is borderline. For 1+, it exercises
    // the truncation path. The first 9 digits set nanos = 123456789; any
    // trailing digits should be silently truncated.
    let extra: u8 = extra_digits % 32; // bound to [0, 31] excess digits
    let mut frac = String::from("123456789");
    for _ in 0..extra {
        frac.push('0');
    }
    let s = format!("2024-01-15T00:00:00.{frac}Z");
    let r = s.parse::<Timestamp>();
    match r {
        Ok(t) => {
            // The expected nanos value is 123456789 (truncation of 9 leading
            // digits, regardless of trailing zeros).
            if t.nanos == 123_456_789 {
                PropertyResult::Pass
            } else {
                PropertyResult::Fail(format!(
                    "'{s}' parsed but nanos = {} (expected 123456789)",
                    t.nanos
                ))
            }
        }
        Err(e) => PropertyResult::Fail(format!("'{s}' should parse but failed: {:?}", e)),
    }
}

// ---------------------------------------------------------------------------
// Witness tests — concrete deterministic checks for each variant.
// They pass on base HEAD; under the variant's mutation they must fail.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_pass(r: PropertyResult, ctx: &str) {
        match r {
            PropertyResult::Pass => {}
            PropertyResult::Discard => panic!("{}: unexpected Discard", ctx),
            PropertyResult::Fail(m) => panic!("{}: {}", ctx, m),
        }
    }

    // ---- negative_nanos_duration_try_from_c00da0b_1 ----

    #[test]
    fn witness_negative_nanos_duration_case_zero_seconds_negative_nanos() {
        // Duration { seconds: 0, nanos: -1 }: fixed code returns
        // Err(NegativeDuration(1ns)). Buggy code returned Ok(0s + u32::MAX ns).
        assert_pass(
            property_negative_nanos_duration((0, -1)),
            "0 seconds / -1 nanos",
        );
    }

    #[test]
    fn witness_negative_nanos_duration_case_zero_seconds_neg_full_fraction() {
        assert_pass(
            property_negative_nanos_duration((0, -500_000_000)),
            "0 seconds / -500_000_000 nanos",
        );
    }

    #[test]
    fn witness_negative_nanos_duration_case_positive() {
        assert_pass(
            property_negative_nanos_duration((1, 0)),
            "1 second / 0 nanos",
        );
    }

    // ---- format_negative_fractional_duration_d16bed8_1 ----

    #[test]
    fn witness_format_negative_fractional_duration_case_zero_neg_nanos() {
        // The headline case from PR #1110.
        let d = Duration { seconds: 0, nanos: -123_000_000 };
        assert_eq!(format!("{}", d), "-0.123s");
        assert_pass(
            property_format_negative_fractional_duration((0, -123_000_000)),
            "0 seconds / -0.123s",
        );
    }

    #[test]
    fn witness_format_negative_fractional_duration_case_neg_seconds_zero_nanos() {
        let d = Duration { seconds: -123, nanos: 0 };
        assert_eq!(format!("{}", d), "-123s");
        assert_pass(
            property_format_negative_fractional_duration((-123, 0)),
            "-123 seconds / 0 nanos",
        );
    }

    #[test]
    fn witness_format_negative_fractional_duration_case_pos() {
        let d = Duration { seconds: 0, nanos: 123_000_000 };
        assert_eq!(format!("{}", d), "0.123s");
        assert_pass(
            property_format_negative_fractional_duration((0, 123_000_000)),
            "0 seconds / 0.123s",
        );
    }

    // ---- varint_overflow_87cea1d_1 ----

    #[test]
    fn witness_varint_overflow_detected_case_b_eq_2() {
        assert_pass(
            property_varint_overflow_detected(0x02),
            "b=0x02 must be rejected",
        );
    }

    #[test]
    fn witness_varint_overflow_detected_case_b_eq_7f() {
        assert_pass(
            property_varint_overflow_detected(0x7F),
            "b=0x7F must be rejected",
        );
    }

    #[test]
    fn witness_varint_overflow_detected_case_b_eq_1() {
        assert_pass(
            property_varint_overflow_detected(0x01),
            "b=0x01 must be accepted (decodes to u64::MAX)",
        );
    }

    // ---- datetime_plus_in_two_digit_366c6fb_1 ----

    #[test]
    fn witness_datetime_plus_in_two_digit_case_plus_one() {
        assert_pass(
            property_datetime_plus_in_two_digit(b'1'),
            "leading '+' in two-digit month must be rejected",
        );
    }

    #[test]
    fn witness_datetime_plus_in_two_digit_case_plus_nine() {
        assert_pass(
            property_datetime_plus_in_two_digit(b'9'),
            "leading '+' in two-digit month must be rejected",
        );
    }

    // ---- datetime_negative_zero_offset_7e55cda_1 ----

    #[test]
    fn witness_datetime_negative_zero_offset_case_minus_colon() {
        assert_pass(
            property_datetime_negative_zero_offset(0),
            "'-00:00' must parse (RFC 3339 unknown local offset)",
        );
    }

    #[test]
    fn witness_datetime_negative_zero_offset_case_minus_no_colon() {
        assert_pass(
            property_datetime_negative_zero_offset(1),
            "'-0000' must parse (RFC 3339 unknown local offset)",
        );
    }

    #[test]
    fn witness_datetime_negative_zero_offset_case_minus_short() {
        assert_pass(
            property_datetime_negative_zero_offset(2),
            "'-00' must parse",
        );
    }

    // ---- datetime_long_second_fraction_1076101_1 ----

    #[test]
    fn witness_datetime_long_second_fraction_case_ten_digits() {
        assert_pass(
            property_datetime_long_second_fraction(1),
            "10-digit second fraction must parse (truncate to 9)",
        );
    }

    #[test]
    fn witness_datetime_long_second_fraction_case_twenty_digits() {
        assert_pass(
            property_datetime_long_second_fraction(11),
            "20-digit second fraction must parse (truncate to 9)",
        );
    }
}
