use crate::domain::error::RbacError;
use crate::domain::permission::Permission;
use std::collections::BTreeSet;

/// A role that aggregates a set of permissions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    id: String,
    name: String,
    description: Option<String>,
    permissions: BTreeSet<Permission>,
}

impl Role {
    /// Creates a new `Role` with a non-empty `id` and `name`.
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Result<Self, RbacError> {
        let id = id.into();
        let name = name.into();
        if id.trim().is_empty() {
            return Err(RbacError::InvalidInput("role id cannot be empty".into()));
        }
        if name.trim().is_empty() {
            return Err(RbacError::InvalidInput("role name cannot be empty".into()));
        }
        Ok(Self {
            id,
            name,
            description: None,
            permissions: BTreeSet::new(),
        })
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn with_permissions<I>(mut self, permissions: I) -> Self
    where
        I: IntoIterator<Item = Permission>,
    {
        self.permissions.extend(permissions);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn permissions(&self) -> &BTreeSet<Permission> {
        &self.permissions
    }

    pub fn grant_permission(&mut self, permission: Permission) -> bool {
        self.permissions.insert(permission)
    }

    pub fn revoke_permission(&mut self, permission: &Permission) -> bool {
        self.permissions.remove(permission)
    }

    pub fn has_permission(&self, required: &Permission) -> bool {
        self.permissions.iter().any(|p| p.grants(required))
    }
}

