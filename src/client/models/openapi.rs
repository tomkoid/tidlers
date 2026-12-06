use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// JSON:API resource identifier used by relationship documents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenApiResourceIdentifier {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: String,
}

/// A relationship's `data` can contain one resource, many resources, or null.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OpenApiRelationshipData {
    One(OpenApiResourceIdentifier),
    Many(Vec<OpenApiResourceIdentifier>),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenApiLinks {
    #[serde(rename = "self")]
    pub self_link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenApiRelationship {
    #[serde(default)]
    pub data: Option<OpenApiRelationshipData>,
    #[serde(default)]
    pub links: Option<OpenApiLinks>,
}

pub type OpenApiRelationships = HashMap<String, OpenApiRelationship>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenApiExternalLink {
    pub href: String,
    pub meta: OpenApiExternalLinkMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenApiExternalLinkMeta {
    #[serde(rename = "type")]
    pub link_type: String,
}
