# PhaseGetMeasurements


## Fields

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `id` | `String` | :heavy_check_mark: | N/A |
| `name` | `String` | :heavy_check_mark: | N/A |
| `outcome` | `Outcome` | :heavy_check_mark: | N/A |
| `units` | `NullableField<String>` | :heavy_minus_sign: | N/A |
| `validators` | `Option<Vec<PhaseGetValidators>>` | :heavy_minus_sign: | N/A |
| `aggregations` | `NullableField<Vec<PhaseGetAggregations>>` | :heavy_minus_sign: | N/A |
| `measured_value` | `Option<serde_json::Value>` | :heavy_minus_sign: | N/A |
| `x_axis` | `NullableField<PhaseGetXAxis>` | :heavy_minus_sign: | X axis of a multi-dimensional measurement. Null when it was created without one: its points are then read by index. Absent on other measurements. |
| `y_axis` | `Option<Vec<PhaseGetYAxis>>` | :heavy_minus_sign: | Y axis series of a multi-dimensional measurement, in the order they were sent. Absent on other measurements. |
| `data_series` | `Option<Vec<PhaseGetDataSeries>>` | :heavy_minus_sign: | Use x_axis and y_axis instead. The same series as one list: the X axis first when there is one, then the Y series. |
| `docstring` | `NullableField<String>` | :heavy_minus_sign: | N/A |
