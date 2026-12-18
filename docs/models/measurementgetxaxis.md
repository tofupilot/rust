# MeasurementGetXAxis

X axis of a multi-dimensional measurement. Null when it was created without one: its points are then read by index. Absent on other measurements.

## Fields

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `data` | `Vec<f64>` | :heavy_check_mark: | Array of numeric data points for this axis. |
| `units` | `Option<String>` | :heavy_minus_sign: | Units of this axis. |
| `name` | `NullableField<String>` | :heavy_minus_sign: | Name of this axis. |
| `description` | `NullableField<String>` | :heavy_minus_sign: | Description of this axis. |
| `validators` | `NullableField<Vec<MeasurementGetXAxisValidators>>` | :heavy_minus_sign: | Validators for this axis. |
| `aggregations` | `NullableField<Vec<MeasurementGetXAxisAggregations>>` | :heavy_minus_sign: | Aggregations computed over this axis. |
