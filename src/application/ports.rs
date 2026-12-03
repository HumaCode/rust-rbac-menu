use crate::domain::error::RbacError;
use crate::domain::menu::MenuItem;
use crate::domain::role::Role;

/// Persistence port for roles.
pub trait RoleRepository: Send + Sync {
    fn save(&self, role: Role) -> Result<(), RbacError>;
    fn find_by_id(&self, id: &str) -> Result<Option<Role>, RbacError>;
    fn delete(&self, id: &str) -> Result<bool, RbacError>;
    fn list(&self) -> Result<Vec<Role>, RbacError>;
}

/// Persistence port for menu items.
pub trait MenuRepository: Send + Sync {
    fn save(&self, item: MenuItem) -> Result<(), RbacError>;
    fn find_by_id(&self, id: &str) -> Result<Option<MenuItem>, RbacError>;
    fn delete(&self, id: &str) -> Result<bool, RbacError>;
    fn list(&self) -> Result<Vec<MenuItem>, RbacError>;
}

