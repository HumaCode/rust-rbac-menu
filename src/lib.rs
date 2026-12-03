//! Clean-architecture RBAC (Role-Based Access Control) menu library.
//!
//! Layers:
//! - [`domain`]: Core entities, value objects, and domain errors.
//! - [`application`]: Repository ports and [`RbacMenuService`].
//! - [`infrastructure`]: Concrete repository adapters (e.g. in-memory store).

pub mod application;
pub mod domain;
pub mod infrastructure;

pub mod prelude {
    pub use crate::application::ports::{MenuRepository, RoleRepository};
    pub use crate::application::service::{MenuQueryOptions, RbacMenuService};
    pub use crate::domain::error::RbacError;
    pub use crate::domain::menu::{MenuItem, MenuNode, PermissionMatchMode};
    pub use crate::domain::permission::Permission;
    pub use crate::domain::role::Role;
    pub use crate::domain::subject::Subject;
    pub use crate::infrastructure::in_memory::{InMemoryMenuRepository, InMemoryRoleRepository};
}
