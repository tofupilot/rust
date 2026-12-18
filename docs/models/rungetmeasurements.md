# RunGetMeasurements


## Fields

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | `String` | :heavy_check_mark: | Measurement ID. |
| `name` | `String` | :heavy_check_mark: | Measurement name. |
| `outcome` | `Outcome` | :heavy_check_mark: | Measurement validation result. |
| `units` | `NullableField<String>` | :heavy_minus_sign: | Units of measurement. Not present for multi-dimensional measurements (units are per data series). |
| `validators` | `Option<Vec<RunGetValidators>>` | :heavy_minus_sign: | Structured validation rules with outcome and expected values. |
| `aggregations` | `NullableField<Vec<RunGetAggregations>>` | :heavy_minus_sign: | Aggregations computed over this measurement. |
| `measured_value` | `Option<serde_json::Value>` | :heavy_minus_sign: | The actual measured value. |
| `x_axis` | `NullableField<RunGetXAxis>` | :heavy_minus_sign: | X axis of a multi-dimensional measurement. Null when it was created without one: its points are then read by index. Absent on other measurements. |
| `y_axis` | `Option<Vec<RunGetYAxis>>` | :heavy_minus_sign: | Y axis series of a multi-dimensional measurement, in the order they were sent. Absent on other measurements. |
| `data_series` | `Option<Vec<RunGetDataSeries>>` | :heavy_minus_sign: | Use x_axis and y_axis instead. The same series as one list: the X axis first when there is one, then the Y series. |
