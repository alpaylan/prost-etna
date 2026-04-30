# prost — ETNA Tasks

Total tasks: 16

## Task Index

| Task | Variant | Framework | Property | Witness |
|------|---------|-----------|----------|---------|
| 001 | `datetime_plus_in_two_digit_366c6fb_1` | proptest | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 002 | `datetime_plus_in_two_digit_366c6fb_1` | quickcheck | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 003 | `datetime_plus_in_two_digit_366c6fb_1` | crabcheck | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 004 | `datetime_plus_in_two_digit_366c6fb_1` | hegel | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 005 | `format_negative_fractional_duration_d16bed8_1` | proptest | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 006 | `format_negative_fractional_duration_d16bed8_1` | quickcheck | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 007 | `format_negative_fractional_duration_d16bed8_1` | crabcheck | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 008 | `format_negative_fractional_duration_d16bed8_1` | hegel | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 009 | `negative_nanos_duration_try_from_c00da0b_1` | proptest | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 010 | `negative_nanos_duration_try_from_c00da0b_1` | quickcheck | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 011 | `negative_nanos_duration_try_from_c00da0b_1` | crabcheck | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 012 | `negative_nanos_duration_try_from_c00da0b_1` | hegel | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 013 | `varint_overflow_87cea1d_1` | proptest | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 014 | `varint_overflow_87cea1d_1` | quickcheck | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 015 | `varint_overflow_87cea1d_1` | crabcheck | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 016 | `varint_overflow_87cea1d_1` | hegel | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |

## Witness Catalog

- `witness_datetime_plus_in_two_digit_case_plus_one` — base passes, variant fails
- `witness_datetime_plus_in_two_digit_case_plus_nine` — base passes, variant fails
- `witness_format_negative_fractional_duration_case_zero_neg_nanos` — base passes, variant fails
- `witness_format_negative_fractional_duration_case_neg_seconds_zero_nanos` — base passes, variant fails
- `witness_format_negative_fractional_duration_case_pos` — base passes, variant fails
- `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` — base passes, variant fails
- `witness_negative_nanos_duration_case_zero_seconds_neg_full_fraction` — base passes, variant fails
- `witness_negative_nanos_duration_case_positive` — base passes, variant fails
- `witness_varint_overflow_detected_case_b_eq_2` — base passes, variant fails
- `witness_varint_overflow_detected_case_b_eq_7f` — base passes, variant fails
- `witness_varint_overflow_detected_case_b_eq_1` — base passes, variant fails
