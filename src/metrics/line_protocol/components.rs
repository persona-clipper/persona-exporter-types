use crate::metrics::line_protocol::GlobalTags;
use crate::metrics::structs::components::ComponentInfo;
use crate::traits::line_protocol::{FromWithMeasurement, InsertGlobalTags};
use influxdb_line_protocol::LineProtocolBuilder;
use influxdb_line_protocol::builder::AfterField;

impl FromWithMeasurement<&ComponentInfo> for LineProtocolBuilder<Vec<u8>, AfterField> {
    fn from_with_name(value: &ComponentInfo, measurement: &str, global_tags: &GlobalTags) -> Self {
        LineProtocolBuilder::new()
            .measurement(measurement)
            .insert_global_tags(global_tags)
            .tag("id", &value.id)
            .tag("name", &value.name)
            .field("temp", f64::from(value.temp))
            .field("critical_temp", f64::from(value.critical_temp))
            .field("max_temp", f64::from(value.max_temp))
    }
}
