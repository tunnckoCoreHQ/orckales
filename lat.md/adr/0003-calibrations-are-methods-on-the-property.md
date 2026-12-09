# Calibrations are methods on the property

A property gets its calibrations from methods, and `oracle_property!` takes only a calibrated property. A property without a calibration does not compile.

A `Property` has no `calibrations` field. The methods `calibrate_trace` and `calibrate_driver` turn it into a `Calibrated`, and `oracle_property!` takes only that type. We chose this for two reasons. A property without a calibration is then a compile error and not a runtime failure. And Rust infers the type of a closure parameter from a method on a value of known type, but not from a constructor inside `vec![..]`, where each calibration closure needed a written `&O::History` type.
