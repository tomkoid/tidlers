use serde::{Deserialize, Serialize};
use serde_json::Map;

use crate::client::models::openapi::{
    OpenApiExternalLink, OpenApiLinks, OpenApiResourceIdentifier,
};

/// JSON:API response created for a playlist collaborator invitation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistShareResponse {
    pub data: PlaylistShareResource,
    #[serde(default)]
    pub links: Option<OpenApiLinks>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistShareResource {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: String,
    #[serde(default)]
    pub attributes: Option<PlaylistShareAttributes>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistShareAttributes {
    #[serde(default)]
    pub access_modes: Vec<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub external_links: Vec<OpenApiExternalLink>,
    #[serde(default)]
    pub password_protected: Option<bool>,
    #[serde(default)]
    pub role: Option<String>,
}

/// JSON:API collaborators relationship response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistMembersResponse {
    #[serde(default)]
    pub data: Vec<OpenApiResourceIdentifier>,
    #[serde(default)]
    pub included: Vec<PlaylistMemberResource>,
    #[serde(default)]
    pub links: Option<OpenApiLinks>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistMemberResource {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: String,
    #[serde(default)]
    pub attributes: Option<PlaylistMemberAttributes>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistMemberAttributes {
    #[serde(default)]
    pub handle: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub nickname: Option<String>,
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::{PlaylistMembersResponse, PlaylistShareResponse};

    #[test]
    fn parses_created_share_and_collaborators_responses() {
        let share: PlaylistShareResponse = serde_json::from_value(serde_json::json!({
            "data": {
                "id": "share-1",
                "type": "shares",
                "attributes": {
                    "accessModes": ["READ", "WRITE"],
                    "code": "invite-code",
                    "createdAt": "2026-01-02T03:04:05Z",
                    "expiresAt": "2026-02-02T03:04:05Z",
                    "externalLinks": [{
                        "href": "https://tidal.com/share/invite-code",
                        "meta": {"type": "TIDAL_SHARING"}
                    }],
                    "passwordProtected": false,
                    "role": "COLLABORATOR"
                }
            }
        }))
        .unwrap();
        let attributes = share.data.attributes.unwrap();
        assert_eq!(share.data.id, "share-1");
        assert_eq!(attributes.role.as_deref(), Some("COLLABORATOR"));
        assert_eq!(attributes.external_links[0].meta.link_type, "TIDAL_SHARING");

        let members: PlaylistMembersResponse = serde_json::from_value(serde_json::json!({
            "data": [{"id": "user-1", "type": "users"}],
            "included": [{
                "id": "user-1",
                "type": "users",
                "attributes": {
                    "handle": "handle",
                    "name": "Member",
                    "nickname": "Nick",
                    "picture": "picture-id",
                    "username": "member",
                    "futureAttribute": true
                }
            }],
            "links": {"self": "/playlists/uuid/relationships/collaborators"}
        }))
        .unwrap();
        assert_eq!(members.data[0].id, "user-1");
        let member = members.included[0].attributes.as_ref().unwrap();
        assert_eq!(member.name.as_deref(), Some("Member"));
        assert_eq!(member.extra["futureAttribute"], true);
    }
}
