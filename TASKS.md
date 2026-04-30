# prost — ETNA Tasks

Total tasks: 12

## Task Index

| Task | Variant | Framework | Property | Witness |
|------|---------|-----------|----------|---------|
| 001 | `format_negative_fractional_duration_d16bed8_1` | proptest | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 002 | `format_negative_fractional_duration_d16bed8_1` | quickcheck | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 003 | `format_negative_fractional_duration_d16bed8_1` | crabcheck | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 004 | `format_negative_fractional_duration_d16bed8_1` | hegel | `FormatNegativeFractionalDuration` | `witness_format_negative_fractional_duration_case_zero_neg_nanos` |
| 005 | `negative_nanos_duration_try_from_c00da0b_1` | proptest | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 006 | `negative_nanos_duration_try_from_c00da0b_1` | quickcheck | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 007 | `negative_nanos_duration_try_from_c00da0b_1` | crabcheck | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 008 | `negative_nanos_duration_try_from_c00da0b_1` | hegel | `NegativeNanosDuration` | `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` |
| 009 | `varint_overflow_87cea1d_1` | proptest | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 010 | `varint_overflow_87cea1d_1` | quickcheck | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 011 | `varint_overflow_87cea1d_1` | crabcheck | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |
| 012 | `varint_overflow_87cea1d_1` | hegel | `VarintOverflowDetected` | `witness_varint_overflow_detected_case_b_eq_2` |

## Witness Catalog

- `witness_format_negative_fractional_duration_case_zero_neg_nanos` — base passes, variant fails
- `witness_format_negative_fractional_duration_case_neg_seconds_zero_nanos` — base passes, variant fails
- `witness_format_negative_fractional_duration_case_pos` — base passes, variant fails
- `witness_negative_nanos_duration_case_zero_seconds_negative_nanos` — base passes, variant fails
- `witness_negative_nanos_duration_case_zero_seconds_neg_full_fraction` — base passes, variant fails
- `witness_negative_nanos_duration_case_positive` — base passes, variant fails
- `witness_varint_overflow_detected_case_b_eq_2` — base passes, variant fails
- `witness_varint_overflow_detected_case_b_eq_7f` — base passes, variant fails
- `witness_varint_overflow_detected_case_b_eq_1` — base passes, variant fails
