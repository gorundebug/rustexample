use serde::{Deserialize, Serialize};

/// User-owned service configuration. This file is preserved by generated merges.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CustomConfig {}

impl CustomConfig {
    pub fn apply_environment(&mut self) -> Result<(), String> {
        Ok(())
    }

    pub fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Config;
    use servicelib::runtime::config::Config as _;

    #[test]
    fn typed_properties_generated_records_preserve_yaml_identifiers() {
        let link = Config::default().links().into_iter().next().unwrap();
        let link_key = format!("{}To{}", link.from, link.to);
        let source = serde_json::json!({
            "services": {"orderService": {"customDelay": "250us"}},
            "dataConnectors": {"orderEvents": {"customLimit": 17}},
            "pools": {"defaultPool": {"customLimit": 19}},
            "modules": {"orderServiceApi": {"customLimit": 23}},
            "types": {"orderState": {"customLimit": 29}},
            "links": {(link_key): {"customLimit": 31}}
        });
        let config: Config = serde_json::from_value(source.clone()).unwrap();
        assert_eq!(
            config.service().properties.duration("customDelay").unwrap(),
            Some(250000)
        );
        let connectors = config.data_connectors();
        let connector = connectors
            .iter()
            .find(|record| record.name() == "Order Events")
            .unwrap();
        assert_eq!(connector.properties().int("customLimit").unwrap(), Some(17));
        assert_eq!(
            config.pools()[0].properties.int("customLimit").unwrap(),
            Some(19)
        );
        let modules = config.modules();
        assert_eq!(
            modules
                .iter()
                .find(|record| record.name == "order_service_api")
                .unwrap()
                .properties
                .int("customLimit")
                .unwrap(),
            Some(23)
        );
        let types = config.types();
        assert_eq!(
            types
                .iter()
                .find(|record| record.name == "OrderState")
                .unwrap()
                .properties
                .int("customLimit")
                .unwrap(),
            Some(29)
        );
        assert_eq!(
            config.links()[0].properties.int("customLimit").unwrap(),
            Some(31)
        );
        let exported = serde_json::to_value(config).unwrap();
        for (section, value) in source.as_object().unwrap() {
            assert_eq!(exported.get(section), Some(value), "section {section}");
        }
    }
}
