use crate::application::ports::{MenuRepository, RoleRepository};
use crate::domain::error::RbacError;
use crate::domain::menu::MenuItem;
use crate::domain::role::Role;
use std::collections::HashMap;
use std::sync::RwLock;

/// Generic thread-safe in-memory key-value store.
#[derive(Debug)]
struct InMemoryStore<T> {
    items: RwLock<HashMap<String, T>>,
}

impl<T> Default for InMemoryStore<T> {
    fn default() -> Self {
        Self {
            items: RwLock::new(HashMap::new()),
        }
    }
}

impl<T: Clone> InMemoryStore<T> {
    fn save(&self, id: String, value: T) -> Result<(), RbacError> {
        let mut guard = self
            .items
            .write()
            .map_err(|_| RbacError::StorageError("repository write lock poisoned".into()))?;
        guard.insert(id, value);
        Ok(())
    }

    fn find_by_id(&self, id: &str) -> Result<Option<T>, RbacError> {
        let guard = self
            .items
            .read()
            .map_err(|_| RbacError::StorageError("repository read lock poisoned".into()))?;
        Ok(guard.get(id).cloned())
    }

    fn delete(&self, id: &str) -> Result<bool, RbacError> {
        let mut guard = self
            .items
            .write()
            .map_err(|_| RbacError::StorageError("repository write lock poisoned".into()))?;
        Ok(guard.remove(id).is_some())
    }

    fn list(&self) -> Result<Vec<T>, RbacError> {
        let guard = self
            .items
            .read()
            .map_err(|_| RbacError::StorageError("repository read lock poisoned".into()))?;
        Ok(guard.values().cloned().collect())
    }
}

/// Thread-safe in-memory implementation of [`RoleRepository`].
#[derive(Debug, Default)]
pub struct InMemoryRoleRepository {
    store: InMemoryStore<Role>,
}

impl InMemoryRoleRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl RoleRepository for InMemoryRoleRepository {
    fn save(&self, role: Role) -> Result<(), RbacError> {
        self.store.save(role.id().to_string(), role)
    }

    fn find_by_id(&self, id: &str) -> Result<Option<Role>, RbacError> {
        self.store.find_by_id(id)
    }

    fn delete(&self, id: &str) -> Result<bool, RbacError> {
        self.store.delete(id)
    }

    fn list(&self) -> Result<Vec<Role>, RbacError> {
        self.store.list()
    }
}

/// Thread-safe in-memory implementation of [`MenuRepository`].
#[derive(Debug, Default)]
pub struct InMemoryMenuRepository {
    store: InMemoryStore<MenuItem>,
}

impl InMemoryMenuRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl MenuRepository for InMemoryMenuRepository {
    fn save(&self, item: MenuItem) -> Result<(), RbacError> {
        self.store.save(item.id().to_string(), item)
    }

    fn find_by_id(&self, id: &str) -> Result<Option<MenuItem>, RbacError> {
        self.store.find_by_id(id)
    }

    fn delete(&self, id: &str) -> Result<bool, RbacError> {
        self.store.delete(id)
    }

    fn list(&self) -> Result<Vec<MenuItem>, RbacError> {
        self.store.list()
    }
}

