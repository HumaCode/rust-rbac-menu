use std::fmt;

/// Domain and application errors for the RBAC menu system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RbacError {
    InvalidInput(String),
    RoleNotFound(String),
    DuplicateRole(String),
    MenuNotFound(String),
    DuplicateMenu(String),
    ParentMenuNotFound(String),
    MenuCycleDetected(String),
    StorageError(String),
}

impl fmt::Display for RbacError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            Self::RoleNotFound(id) => write!(f, "role not found: {id}"),
            Self::DuplicateRole(id) => write!(f, "role already exists: {id}"),
            Self::MenuNotFound(id) => write!(f, "menu item not found: {id}"),
            Self::DuplicateMenu(id) => write!(f, "menu item already exists: {id}"),
            Self::ParentMenuNotFound(id) => write!(f, "parent menu item not found: {id}"),
            Self::MenuCycleDetected(id) => write!(f, "cycle detected in menu hierarchy at: {id}"),
            Self::StorageError(msg) => write!(f, "storage error: {msg}"),
        }
    }
}

impl std::error::Error for RbacError {}

