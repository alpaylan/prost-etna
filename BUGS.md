# prost — Injected Bugs

prost — a Protocol Buffers implementation for Rust. ETNA workload mining bug fixes from prost / prost-types runtime.

Total mutations: 3

## Bug Index

| # | Variant | Name | Location | Injection | Fix Commit |
|---|---------|------|----------|-----------|------------|
| 1 | `format_negative_fractional_duration_d16bed8_1` | `format_negative_fractional_duration` | `prost-types/src/duration.rs:111` | `patch` | `d16bed88bb45abc6bbea92c9a42c454d8a194ec3` |
| 2 | `negative_nanos_duration_try_from_c00da0b_1` | `negative_nanos_duration_try_from` | `prost-types/src/duration.rs:94` | `patch` | `c00da0bc71ccd35c0e859a4dbf6260260b535c30` |
| 3 | `varint_overflow_87cea1d_1` | `varint_overflow` | `prost/src/encoding/varint.rs:140` | `patch` | `87cea1d49a4e5df1d4bfd3c26045a444c5f37955` |

## Property Mapping

| Variant | Property | Witness(es) |
|---------|----------|-------------|
| `format_negative_fractional_duration_d16bed8_1` | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos`, `witness_format_negative_fractional_duration_case_neg_seconds_zero_nanos`, `witness_format_negative_fractional_duration_case_pos` |
| `negative_nanos_duration_try_from_c00da0b_1` | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos`, `witness_negative_nanos_duration_case_zero_seconds_neg_full_fraction`, `witness_negative_nanos_duration_case_positive` |
| `varint_overflow_87cea1d_1` | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2`, `witness_varint_overflow_detected_case_b_eq_7f`, `witness_varint_overflow_detected_case_b_eq_1` |

## Framework Coverage

| Property | proptest | quickcheck | crabcheck | hegel |
|----------|---------:|-----------:|----------:|------:|
| `FormatNegativeFractionalDuration` | ✓ | ✓ | ✓ | ✓ |
| `NegativeNanosDuration` | ✓ | ✓ | ✓ | ✓ |
| `VarintOverflowDetected` | ✓ | ✓ | ✓ | ✓ |

## Bug Details

### 1. format_negative_fractional_duration

- **Variant**: `format_negative_fractional_duration_d16bed8_1`
- **Location**: `prost-types/src/duration.rs:111` (inside `fmt::Display for Duration::fmt`)
- **Property**: `FormatNegativeFractionalDuration`
- **Witness(es)**:
  - `witness_format_negative_fractional_duration_case_zero_neg_nanos`
  - `witness_format_negative_fractional_duration_case_neg_seconds_zero_nanos`
  - `witness_format_negative_fractional_duration_case_pos`
- **Source**: [#1110](https://github.com/tokio-rs/prost/pull/1110) — fix(prost-types): Format negative fractional duration (#1110)
  > `Duration`'s `Display` impl decided whether to emit a leading `-` based on `self.seconds < 0 && self.nanos < 0`. For a sub-second negative duration like `Duration { seconds: 0, nanos: -123_000_000 }` the AND short-circuits on `0 < 0 == false` and the formatted output drops the sign — `0.123s` instead of `-0.123s`. The fix replaces `&&` with `||` so any negative input field forces the leading minus.
- **Fix commit**: `d16bed88bb45abc6bbea92c9a42c454d8a194ec3` — fix(prost-types): Format negative fractional duration (#1110)
- **Invariant violated**: `format!("{}", Duration { seconds, nanos })` prefixes the output with a leading `-` whenever **at least one** of `seconds` or `nanos` is strictly negative. For sub-second negative durations whose seconds component is exactly zero (e.g. `nanos = -123_000_000`), the minus sign must still appear.
- **How the mutation triggers**: The buggy guard reads `if self.seconds < 0 && self.nanos < 0`. With `seconds = 0`, the AND short-circuits even when `nanos < 0`, so the leading minus is dropped and `Duration { 0, -123_000_000 }` formats as `0.123s` instead of `-0.123s`. The property compares the leading-`-` predicate of the formatted string against `seconds < 0 || nanos < 0` over `nanos ∈ [-1e9, 1e9]`.

### 2. negative_nanos_duration_try_from

- **Variant**: `negative_nanos_duration_try_from_c00da0b_1`
- **Location**: `prost-types/src/duration.rs:94` (inside `TryFrom<Duration> for time::Duration::try_from`)
- **Property**: `NegativeNanosDuration`
- **Witness(es)**:
  - `witness_negative_nanos_duration_case_zero_seconds_negative_nanos`
  - `witness_negative_nanos_duration_case_zero_seconds_neg_full_fraction`
  - `witness_negative_nanos_duration_case_positive`
- **Source**: [#803](https://github.com/tokio-rs/prost/pull/803) — Fix issue with negative nanos in Duration::try_from(), and add tests (#803)
  > `std::time::Duration::try_from(prost_types::Duration { seconds, nanos })` previously short-circuited on `seconds >= 0`, which silently accepted `Duration { seconds: 0, nanos: -1 }` and produced `time::Duration::new(0, u32::MAX)` (the result of casting `-1i32` to `u32`). The fix adds the missing `&& duration.nanos >= 0` guard so a non-canonical zero-second / negative-nanos input is rejected as `DurationError::NegativeDuration` like every other negative value.
- **Fix commit**: `c00da0bc71ccd35c0e859a4dbf6260260b535c30` — Fix issue with negative nanos in Duration::try_from(), and add tests (#803)
- **Invariant violated**: `std::time::Duration::try_from(d)` must return `Ok(td)` when the normalized `d` is non-negative (with `td` carrying the same number of nanoseconds), and `Err(DurationError::NegativeDuration(td_abs))` when the normalized `d` is negative (with `td_abs` carrying the magnitude). In particular, `Duration { seconds: 0, nanos: -1 }` must produce `Err`, not `Ok` — its sign is encoded entirely in the nanos field.
- **How the mutation triggers**: The buggy guard reads `if duration.seconds >= 0 {`, missing the `&& duration.nanos >= 0` condition. For `Duration { seconds: 0, nanos: -1 }` (or any zero-second negative-nanos input), `seconds >= 0` succeeds, so the code constructs `time::Duration::new(0, (-1i32) as u32)` — the cast yields `u32::MAX`, ~4.29 seconds, instead of an error. The property generates `(seconds, nanos)` and asserts the Ok/Err discrimination matches the normalized sign.

### 3. varint_overflow

- **Variant**: `varint_overflow_87cea1d_1`
- **Location**: `prost/src/encoding/varint.rs:140` (inside `decode_varint_slice`)
- **Property**: `VarintOverflowDetected`
- **Witness(es)**:
  - `witness_varint_overflow_detected_case_b_eq_2`
  - `witness_varint_overflow_detected_case_b_eq_7f`
  - `witness_varint_overflow_detected_case_b_eq_1`
- **Source**: [#527](https://github.com/tokio-rs/prost/pull/527) — Protect encoding::decode_varint from overflow (#527)
  > `decode_varint` (both the unrolled-slice fast path and the byte-by-byte slow path) accepted any 10-byte LEB128 sequence without checking whether the final byte's high bits would overflow `u64`. A trailing byte of `0x02` or higher decoded to a value that wrapped silently rather than producing a `DecodeError`. The fix rejects 10-byte varints whose 10th byte is `>= 0x02` (only `0x00` and `0x01` keep the result inside `u64::MAX`).
- **Fix commit**: `87cea1d49a4e5df1d4bfd3c26045a444c5f37955` — Protect encoding::decode_varint from overflow (#527)
- **Invariant violated**: `decode_varint(buf)` over a 10-byte input `[0xFF; 9] ++ [b]` must return `Ok(_)` only when `b ∈ {0x00, 0x01}` (those decode to values `≤ u64::MAX`); for any `b` in `[0x02, 0x7F]` (no continuation bit, but a payload that would overflow `u64`), `decode_varint` must return an error rather than silently truncating.
- **How the mutation triggers**: The buggy fast path tests `if b < 0x80`, accepting any final byte and dropping the high overflow bits. The buggy slow path returns `Ok(value)` from the loop without checking the `count == 9 && byte >= 0x02` condition. Both buggy variants accept payloads like `[0xFF; 9, 0x02]` and yield arbitrary truncated 64-bit values. The property iterates over `b: u8` (high bit cleared) and asserts the decoder's success domain matches `{0, 1}`.
