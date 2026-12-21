use serde::{Deserialize, Serialize};
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NodeConfig {
    pub mode: String,
    #[serde(rename = "child_node")]
    pub child_node: Option<ChildNodeConfig>,
    #[serde(rename = "parent_node")]
    pub parent_node: Option<ParentNodeConfig>,
    #[serde(rename = "control")]
    pub control: Option<ControlConfig>,
}
impl Default for NodeConfig {
    fn default() -> Self {
        NodeConfig {
            mode: "single_server".to_string(),
            child_node: Some(ChildNodeConfig::default()),
            parent_node: Some(ParentNodeConfig::default()),
            control:Some(ControlConfig::default()),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChildNodeConfig {
    pub name: String,
    pub secret: String,
    pub force_cross_subnet_connection: bool,
    pub ip: String,
}
impl Default for ChildNodeConfig {
    fn default() -> Self {
        ChildNodeConfig {
            name: "Server1".to_string(),
            secret: "".to_string(),
            force_cross_subnet_connection: false,
            ip: "127.0.0.1:32757".to_string(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ParentNodeConfig {
    pub ip: String,
    pub port: u16,
    pub secret: String,
}
impl Default for ParentNodeConfig {
    fn default() -> Self {
        ParentNodeConfig {
            ip: "0.0.0.0".to_string(),
            port: 32754,
            secret: "".to_string(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ControlConfig {
    pub is_web: bool,
    pub is_cli: bool,
    pub web: Option<WebConfig>,
}
impl Default for ControlConfig {
    fn default() -> Self {
        ControlConfig {
            is_web: false,
            is_cli: false,
            web: Some(WebConfig::default()),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WebConfig {
    pub ip: String,
    pub port: u16,
    pub parent_node_ip: String,
    pub secret: String,
}
impl Default for WebConfig {
    fn default() -> Self {
        WebConfig {
            ip: "0.0.0.0".to_string(),
            port: 8080,
            parent_node_ip: "127.0.0.1:32754".to_string(),
            secret: "".to_string(),
        }
    }
}

// node: crate::node::NodeConfig {
//     mode: "single_server".to_string(),
//     child_node: Some(crate::node::ChildNodeConfig {
//         name: "Server1".to_string(),
//         secret: "".to_string(),
//         force_cross_subnet_connection: false,
//         ip: "127.0.0.1:32757".to_string(),
//     }),
//     parent_node: Some(crate::node::ParentNodeConfig {
//         ip: "0.0.0.0".to_string(),
//         port: 32754,
//         secret: "".to_string(),
//     }),
//     control: Some(crate::node::ControlConfig {
//         is_web: false,
//         is_cli: false,
//         web: Some(crate::node::WebConfig {
//             ip: "0.0.0.0".to_string(),
//             port: 8080,
//             parent_node_ip: "127.0.0.1:32754".to_string(),
//             secret: "".to_string(),
//         }),
//     }),
// },
