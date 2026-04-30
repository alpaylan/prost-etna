// ETNA workload runner for prost.
//
// Usage: cargo run --release --bin etna -- <tool> <property>
//   tool:     etna | proptest | quickcheck | crabcheck | hegel
//   property: NegativeNanosDuration | FormatNegativeFractionalDuration
//             | VarintOverflowDetected | All
//
// Each invocation prints exactly one JSON line to stdout with fields:
//   status, tests, discards, time, counterexample, error, tool, property.
// Exit status is always 0 except for arg-parse errors. Non-zero exits become
// `status: aborted` records in etna's store.jsonl.

use crabcheck::quickcheck as crabcheck_qc;
use hegel::{generators as hgen, Hegel, Settings as HegelSettings};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestCaseError, TestRunner};
use prost_etna_glue::{
    property_datetime_long_second_fraction, property_datetime_negative_zero_offset,
    property_datetime_plus_in_two_digit, property_format_negative_fractional_duration,
    property_negative_nanos_duration, property_varint_overflow_detected, PropertyResult,
};
use quickcheck::{QuickCheck, ResultStatus, TestResult};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration as StdDuration, Instant};

#[derive(Default, Clone, Copy)]
struct Metrics {
    inputs: u64,
    elapsed_us: u128,
}

impl Metrics {
    fn combine(self, other: Metrics) -> Metrics {
        Metrics {
            inputs: self.inputs + other.inputs,
            elapsed_us: self.elapsed_us + other.elapsed_us,
        }
    }
}

type Outcome = (Result<(), String>, Metrics);

fn to_err(r: PropertyResult) -> Result<(), String> {
    match r {
        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
        PropertyResult::Fail(m) => Err(m),
    }
}

const ALL_PROPERTIES: &[&str] = &[
    "NegativeNanosDuration",
    "FormatNegativeFractionalDuration",
    "VarintOverflowDetected",
    "DatetimePlusInTwoDigit",
    "DatetimeNegativeZeroOffset",
    "DatetimeLongSecondFraction",
];

fn run_all<F: FnMut(&str) -> Outcome>(mut f: F) -> Outcome {
    let mut total = Metrics::default();
    let mut final_status: Result<(), String> = Ok(());
    for p in ALL_PROPERTIES {
        let (r, m) = f(p);
        total = total.combine(m);
        if r.is_err() && final_status.is_ok() {
            final_status = r;
        }
    }
    (final_status, total)
}

// ---- etna (deterministic witness-shaped inputs) ----

fn run_etna_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_etna_property);
    }
    let t0 = Instant::now();
    let result = match property {
        "NegativeNanosDuration" => to_err(property_negative_nanos_duration((0, -1))),
        "FormatNegativeFractionalDuration" => {
            to_err(property_format_negative_fractional_duration((0, -123_000_000)))
        }
        "VarintOverflowDetected" => to_err(property_varint_overflow_detected(0x02)),
        "DatetimePlusInTwoDigit" => to_err(property_datetime_plus_in_two_digit(b'1')),
        "DatetimeNegativeZeroOffset" => to_err(property_datetime_negative_zero_offset(0)),
        "DatetimeLongSecondFraction" => to_err(property_datetime_long_second_fraction(1)),
        _ => {
            return (
                Err(format!("Unknown property for etna: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    (
        result,
        Metrics {
            inputs: 1,
            elapsed_us,
        },
    )
}

// ---- proptest ----

fn duration_input_strategy() -> BoxedStrategy<(i8, i32)> {
    // The negative-nanos / negative-fractional bugs only trigger when the
    // *normalized* duration has `seconds == 0` and `nanos < 0`, i.e. inputs
    // that fall in `seconds ∈ {-1, 0}` and `|nanos| < 1e9`. The properties
    // accept `i8` for seconds (cast to `i64` inside the property) so all
    // four frameworks — including crabcheck, whose default `i64` Arbitrary
    // is uniform full-range — pick `seconds == 0` with a finite probability
    // and detect the bug within the configured budget.
    prop_oneof![
        4 => (-1i8..=1, -1_000_000_000i32..=1_000_000_000),
        2 => (any::<i8>(), -1_000_000_000i32..=1_000_000_000),
        1 => (any::<i8>(), any::<i32>()),
    ]
    .boxed()
}

fn varint_input_strategy() -> BoxedStrategy<u8> {
    // Generate any byte; the property discards bytes with high bit set.
    any::<u8>().boxed()
}

fn datetime_digit_strategy() -> BoxedStrategy<u8> {
    // ASCII digits '0'..='9'; the property discards anything else.
    (b'0'..=b'9').boxed()
}

fn run_proptest_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_proptest_property);
    }
    let counter = Arc::new(AtomicU64::new(0));
    let t0 = Instant::now();
    let mut runner = TestRunner::new(ProptestConfig {
        cases: 1024,
        ..ProptestConfig::default()
    });
    let c = counter.clone();
    let result: Result<(), String> = match property {
        "NegativeNanosDuration" => runner
            .run(&duration_input_strategy(), move |args| {
                c.fetch_add(1, Ordering::Relaxed);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_negative_nanos_duration(args)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({:?})", args)))
                    }
                }
            })
            .map_err(|e| match e {
                proptest::test_runner::TestError::Fail(r, _) => r.to_string(),
                other => other.to_string(),
            }),
        "FormatNegativeFractionalDuration" => runner
            .run(&duration_input_strategy(), move |args| {
                c.fetch_add(1, Ordering::Relaxed);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_format_negative_fractional_duration(args)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({:?})", args)))
                    }
                }
            })
            .map_err(|e| match e {
                proptest::test_runner::TestError::Fail(r, _) => r.to_string(),
                other => other.to_string(),
            }),
        "VarintOverflowDetected" => runner
            .run(&varint_input_strategy(), move |args| {
                c.fetch_add(1, Ordering::Relaxed);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_varint_overflow_detected(args)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("(0x{:02x})", args)))
                    }
                }
            })
            .map_err(|e| match e {
                proptest::test_runner::TestError::Fail(r, _) => r.to_string(),
                other => other.to_string(),
            }),
        "DatetimePlusInTwoDigit" => runner
            .run(&datetime_digit_strategy(), move |args| {
                c.fetch_add(1, Ordering::Relaxed);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_datetime_plus_in_two_digit(args)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({:?})", args as char)))
                    }
                }
            })
            .map_err(|e| match e {
                proptest::test_runner::TestError::Fail(r, _) => r.to_string(),
                other => other.to_string(),
            }),
        "DatetimeNegativeZeroOffset" => runner
            .run(&any::<u8>().boxed(), move |args| {
                c.fetch_add(1, Ordering::Relaxed);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_datetime_negative_zero_offset(args)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({})", args)))
                    }
                }
            })
            .map_err(|e| match e {
                proptest::test_runner::TestError::Fail(r, _) => r.to_string(),
                other => other.to_string(),
            }),
        "DatetimeLongSecondFraction" => runner
            .run(&any::<u8>().boxed(), move |args| {
                c.fetch_add(1, Ordering::Relaxed);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_datetime_long_second_fraction(args)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({})", args)))
                    }
                }
            })
            .map_err(|e| match e {
                proptest::test_runner::TestError::Fail(r, _) => r.to_string(),
                other => other.to_string(),
            }),
        _ => {
            return (
                Err(format!("Unknown property for proptest: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = counter.load(Ordering::Relaxed);
    (result, Metrics { inputs, elapsed_us })
}

// ---- quickcheck ----

static QC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn qc_negative_nanos_duration(seconds: i8, nanos: i32) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_negative_nanos_duration((seconds, nanos)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_format_negative_fractional_duration(seconds: i8, nanos: i32) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_format_negative_fractional_duration((seconds, nanos)) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_varint_overflow_detected(b: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_varint_overflow_detected(b) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_datetime_plus_in_two_digit(d: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_datetime_plus_in_two_digit(d) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_datetime_negative_zero_offset(s: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_datetime_negative_zero_offset(s) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_datetime_long_second_fraction(d: u8) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_datetime_long_second_fraction(d) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn run_quickcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_quickcheck_property);
    }
    QC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let result = match property {
        "NegativeNanosDuration" => QuickCheck::new()
            .tests(200)
            .max_tests(2000)
            .max_time(StdDuration::from_secs(86_400))
            .quicktest(qc_negative_nanos_duration as fn(i8, i32) -> TestResult),
        "FormatNegativeFractionalDuration" => QuickCheck::new()
            .tests(200)
            .max_tests(2000)
            .max_time(StdDuration::from_secs(86_400))
            .quicktest(qc_format_negative_fractional_duration as fn(i8, i32) -> TestResult),
        "VarintOverflowDetected" => QuickCheck::new()
            .tests(200)
            .max_tests(20_000)
            .max_time(StdDuration::from_secs(86_400))
            .quicktest(qc_varint_overflow_detected as fn(u8) -> TestResult),
        "DatetimePlusInTwoDigit" => QuickCheck::new()
            .tests(200)
            .max_tests(2_000)
            .max_time(StdDuration::from_secs(86_400))
            .quicktest(qc_datetime_plus_in_two_digit as fn(u8) -> TestResult),
        "DatetimeNegativeZeroOffset" => QuickCheck::new()
            .tests(200)
            .max_tests(2_000)
            .max_time(StdDuration::from_secs(86_400))
            .quicktest(qc_datetime_negative_zero_offset as fn(u8) -> TestResult),
        "DatetimeLongSecondFraction" => QuickCheck::new()
            .tests(200)
            .max_tests(2_000)
            .max_time(StdDuration::from_secs(86_400))
            .quicktest(qc_datetime_long_second_fraction as fn(u8) -> TestResult),
        _ => {
            return (
                Err(format!("Unknown property for quickcheck: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = QC_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match result.status {
        ResultStatus::Finished => Ok(()),
        ResultStatus::Failed { arguments } => Err(format!("({})", arguments.join(" "))),
        ResultStatus::Aborted { err } => Err(format!("aborted: {err:?}")),
        ResultStatus::TimedOut => Err("timed out".to_string()),
        ResultStatus::GaveUp => Err(format!(
            "gave up: passed={}, discarded={}",
            result.n_tests_passed, result.n_tests_discarded
        )),
    };
    (status, metrics)
}

// ---- crabcheck ----

static CC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn cc_negative_nanos_duration(args: (i8, i32)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_negative_nanos_duration(args) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_format_negative_fractional_duration(args: (i8, i32)) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_format_negative_fractional_duration(args) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_varint_overflow_detected(b: u8) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_varint_overflow_detected(b) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_datetime_plus_in_two_digit(d: u8) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_datetime_plus_in_two_digit(d) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_datetime_negative_zero_offset(s: u8) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_datetime_negative_zero_offset(s) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_datetime_long_second_fraction(d: u8) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_datetime_long_second_fraction(d) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn run_crabcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_crabcheck_property);
    }
    CC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let cfg = crabcheck_qc::Config { tests: 20_000 };
    let result = match property {
        "NegativeNanosDuration" => crabcheck_qc::quickcheck_with_config(
            cfg,
            cc_negative_nanos_duration as fn((i8, i32)) -> Option<bool>,
        ),
        "FormatNegativeFractionalDuration" => crabcheck_qc::quickcheck_with_config(
            cfg,
            cc_format_negative_fractional_duration as fn((i8, i32)) -> Option<bool>,
        ),
        "VarintOverflowDetected" => crabcheck_qc::quickcheck_with_config(
            cfg,
            cc_varint_overflow_detected as fn(u8) -> Option<bool>,
        ),
        "DatetimePlusInTwoDigit" => crabcheck_qc::quickcheck_with_config(
            cfg,
            cc_datetime_plus_in_two_digit as fn(u8) -> Option<bool>,
        ),
        "DatetimeNegativeZeroOffset" => crabcheck_qc::quickcheck_with_config(
            cfg,
            cc_datetime_negative_zero_offset as fn(u8) -> Option<bool>,
        ),
        "DatetimeLongSecondFraction" => crabcheck_qc::quickcheck_with_config(
            cfg,
            cc_datetime_long_second_fraction as fn(u8) -> Option<bool>,
        ),
        _ => {
            return (
                Err(format!("Unknown property for crabcheck: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = CC_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match result.status {
        crabcheck_qc::ResultStatus::Finished => Ok(()),
        crabcheck_qc::ResultStatus::Failed { arguments } => {
            Err(format!("({})", arguments.join(" ")))
        }
        crabcheck_qc::ResultStatus::TimedOut => Err("timed out".to_string()),
        crabcheck_qc::ResultStatus::GaveUp => Err(format!(
            "gave up: passed={}, discarded={}",
            result.passed, result.discarded
        )),
        crabcheck_qc::ResultStatus::Aborted { error } => Err(format!("aborted: {error}")),
    };
    (status, metrics)
}

// ---- hegel ----

static HG_COUNTER: AtomicU64 = AtomicU64::new(0);

fn hegel_settings() -> HegelSettings {
    HegelSettings::new()
        .test_cases(200)
        .suppress_health_check(hegel::HealthCheck::all())
}

fn run_hegel_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_hegel_property);
    }
    HG_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let settings = hegel_settings();
    let run_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match property {
        "NegativeNanosDuration" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let seconds = tc.draw(hgen::integers::<i8>());
                let nanos = tc.draw(hgen::integers::<i32>());
                let cex = format!("({:?})", (seconds, nanos));
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_negative_nanos_duration((seconds, nanos))
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{cex}"),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "FormatNegativeFractionalDuration" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let seconds = tc.draw(hgen::integers::<i8>());
                let nanos = tc.draw(hgen::integers::<i32>());
                let cex = format!("({:?})", (seconds, nanos));
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_format_negative_fractional_duration((seconds, nanos))
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{cex}"),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "VarintOverflowDetected" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let b = tc.draw(hgen::integers::<u8>());
                let cex = format!("(0x{:02x})", b);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_varint_overflow_detected(b)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{cex}"),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "DatetimePlusInTwoDigit" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let d = tc.draw(hgen::integers::<u8>());
                let cex = format!("({:?})", d as char);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_datetime_plus_in_two_digit(d)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{cex}"),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "DatetimeNegativeZeroOffset" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let s = tc.draw(hgen::integers::<u8>());
                let cex = format!("({})", s);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_datetime_negative_zero_offset(s)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{cex}"),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "DatetimeLongSecondFraction" => {
            Hegel::new(|tc: hegel::TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let d = tc.draw(hgen::integers::<u8>());
                let cex = format!("({})", d);
                let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_datetime_long_second_fraction(d)
                }));
                match res {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("{cex}"),
                }
            })
            .settings(settings.clone())
            .run();
        }
        _ => panic!("__unknown_property:{property}"),
    }));
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = HG_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match run_result {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "hegel panicked with non-string payload".to_string()
            };
            if let Some(rest) = msg.strip_prefix("__unknown_property:") {
                return (
                    Err(format!("Unknown property for hegel: {rest}")),
                    Metrics::default(),
                );
            }
            Err(msg
                .strip_prefix("Property test failed: ")
                .unwrap_or(&msg)
                .to_string())
        }
    };
    (status, metrics)
}

fn run(tool: &str, property: &str) -> Outcome {
    match tool {
        "etna" => run_etna_property(property),
        "proptest" => run_proptest_property(property),
        "quickcheck" => run_quickcheck_property(property),
        "crabcheck" => run_crabcheck_property(property),
        "hegel" => run_hegel_property(property),
        _ => (Err(format!("Unknown tool: {tool}")), Metrics::default()),
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn emit_json(
    tool: &str,
    property: &str,
    status: &str,
    metrics: Metrics,
    counterexample: Option<&str>,
    error: Option<&str>,
) {
    let cex = counterexample.map_or("null".to_string(), json_str);
    let err = error.map_or("null".to_string(), json_str);
    println!(
        "{{\"status\":{},\"tests\":{},\"discards\":0,\"time\":{},\"counterexample\":{},\"error\":{},\"tool\":{},\"property\":{}}}",
        json_str(status),
        metrics.inputs,
        json_str(&format!("{}us", metrics.elapsed_us)),
        cex,
        err,
        json_str(tool),
        json_str(property),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <tool> <property>", args[0]);
        eprintln!("Tools: etna | proptest | quickcheck | crabcheck | hegel");
        eprintln!(
            "Properties: NegativeNanosDuration | FormatNegativeFractionalDuration | VarintOverflowDetected | DatetimePlusInTwoDigit | DatetimeNegativeZeroOffset | DatetimeLongSecondFraction | All"
        );
        std::process::exit(2);
    }
    let (tool, property) = (args[1].as_str(), args[2].as_str());

    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(tool, property)));
    std::panic::set_hook(previous_hook);

    let (result, metrics) = match caught {
        Ok(outcome) => outcome,
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = payload.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "panic with non-string payload".to_string()
            };
            emit_json(
                tool,
                property,
                "aborted",
                Metrics::default(),
                None,
                Some(&format!("adapter panic: {msg}")),
            );
            return;
        }
    };

    match result {
        Ok(()) => emit_json(tool, property, "passed", metrics, None, None),
        Err(msg) => emit_json(tool, property, "failed", metrics, Some(&msg), None),
    }
}
