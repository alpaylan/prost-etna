# prost — ETNA Tasks

Total tasks: 24

## Task Index

| Task | Variant | Framework | Property | Witness |
|------|---------|-----------|----------|---------|
| 001 | `datetime_long_second_fraction_1076101_1` | proptest | `DatetimeLongSecondFraction` | `witness_datetime_long_second_fraction_case_ten_digits` |
| 002 | `datetime_long_second_fraction_1076101_1` | quickcheck | `DatetimeLongSecondFraction` | `witness_datetime_long_second_fraction_case_ten_digits` |
| 003 | `datetime_long_second_fraction_1076101_1` | crabcheck | `DatetimeLongSecondFraction` | `witness_datetime_long_second_fraction_case_ten_digits` |
| 004 | `datetime_long_second_fraction_1076101_1` | hegel | `DatetimeLongSecondFraction` | `witness_datetime_long_second_fraction_case_ten_digits` |
| 005 | `datetime_negative_zero_offset_7e55cda_1` | proptest | `DatetimeNegativeZeroOffset` | `witness_datetime_negative_zero_offset_case_minus_colon` |
| 006 | `datetime_negative_zero_offset_7e55cda_1` | quickcheck | `DatetimeNegativeZeroOffset` | `witness_datetime_negative_zero_offset_case_minus_colon` |
| 007 | `datetime_negative_zero_offset_7e55cda_1` | crabcheck | `DatetimeNegativeZeroOffset` | `witness_datetime_negative_zero_offset_case_minus_colon` |
| 008 | `datetime_negative_zero_offset_7e55cda_1` | hegel | `DatetimeNegativeZeroOffset` | `witness_datetime_negative_zero_offset_case_minus_colon` |
| 009 | `datetime_plus_in_two_digit_366c6fb_1` | proptest | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 010 | `datetime_plus_in_two_digit_366c6fb_1` | quickcheck | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 011 | `datetime_plus_in_two_digit_366c6fb_1` | crabcheck | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 012 | `datetime_plus_in_two_digit_366c6fb_1` | hegel | `DatetimePlusInTwoDigit` | `witness_datetime_plus_in_two_digit_case_plus_one` |
| 013 | `format_negative_fractional_duration_d16bed8_1` | proptest | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 014 | `format_negative_fractional_duration_d16bed8_1` | quickcheck | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 015 | `format_negative_fractional_duration_d16bed8_1` | crabcheck | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 016 | `format_negative_fractional_duration_d16bed8_1` | hegel | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 017 | `negative_nanos_duration_try_from_c00da0b_1` | proptest | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 018 | `negative_nanos_duration_try_from_c00da0b_1` | quickcheck | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 019 | `negative_nanos_duration_try_from_c00da0b_1` | crabcheck | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 020 | `negative_nanos_duration_try_from_c00da0b_1` | hegel | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 021 | `varint_overflow_87cea1d_1` | proptest | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 022 | `varint_overflow_87cea1d_1` | quickcheck | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 023 | `varint_overflow_87cea1d_1` | crabcheck | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 024 | `varint_overflow_87cea1d_1` | hegel | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |

## Witness Catalog

- `witness_datetime_long_second_fraction_case_ten_digits` — base passes, variant fails
- `witness_datetime_long_second_fraction_case_twenty_digits` — base passes, variant fails
- `witness_datetime_negative_zero_offset_case_minus_colon` — base passes, variant fails
- `witness_datetime_negative_zero_offset_case_minus_no_colon` — base passes, variant fails
- `witness_datetime_negative_zero_offset_case_minus_short` — base passes, variant fails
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
