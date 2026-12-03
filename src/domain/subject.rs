use crate::domain::error::RbacError;
use crate::domain::permission::Permission;
use std::collections::BTreeSet;

/// Represents an authenticated actor (user or service) whose access is being evaluated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject {
    id: String,
    role_ids: BTreeSet<String>,
    direct_permissions: BTreeSet<Permission>,
}

impl Subject {
    /// Creates a new `Subject` with a non-empty `id`.
    pub fn new(id: impl Into<String>) -> Result<Self, RbacError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(RbacError::InvalidInput("subject id cannot be empty".into()));
        }
        Ok(Self {
            id,
            role_ids: BTreeSet::new(),
            direct_permissions: BTreeSet::new(),
        })
    }

    pub fn with_roles<I, S>(mut self, roles: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.role_ids.extend(roles.into_iter().map(Into::into));
        self
    }

    pub fn with_direct_permissions<I>(mut self, permissions: I) -> Self
    where
        I: IntoIterator<Item = Permission>,
    {
        self.direct_permissions.extend(permissions);
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn role_ids(&self) -> &BTreeSet<String> {
        &self.role_ids
    }

    pub fn direct_permissions(&self) -> &BTreeSet<Permission> {
        &self.direct_permissions
    }

    pub fn assign_role(&mut self, role_id: impl Into<String>) -> bool {
        self.role_ids.insert(role_id.into())
    }

    pub fn unassign_role(&mut self, role_id: &str) -> bool {
        self.role_ids.remove(role_id)
    }
}

