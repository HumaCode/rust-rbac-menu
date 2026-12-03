use crate::application::ports::{MenuRepository, RoleRepository};
use crate::domain::error::RbacError;
use crate::domain::menu::{MenuItem, MenuNode};
use crate::domain::permission::Permission;
use crate::domain::role::Role;
use crate::domain::subject::Subject;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Options controlling how the visible menu tree is resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuQueryOptions {
    /// Include items marked as `hidden`.
    pub include_hidden: bool,
    /// Omit group/container items (items without a `path`) when none of their children are visible.
    pub prune_empty_containers: bool,
}

impl Default for MenuQueryOptions {
    fn default() -> Self {
        Self {
            include_hidden: false,
            prune_empty_containers: true,
        }
    }
}

/// Application service orchestrating RBAC checks and menu tree resolution.
pub struct RbacMenuService<R, M> {
    role_repo: R,
    menu_repo: M,
}

impl<R, M> RbacMenuService<R, M>
where
    R: RoleRepository,
    M: MenuRepository,
{
    pub fn new(role_repo: R, menu_repo: M) -> Self {
        Self {
            role_repo,
            menu_repo,
        }
    }

    /// Registers a new role. Fails if a role with the same ID already exists.
    pub fn create_role(&self, role: Role) -> Result<(), RbacError> {
        if self.role_repo.find_by_id(role.id())?.is_some() {
            return Err(RbacError::DuplicateRole(role.id().to_string()));
        }
        self.role_repo.save(role)
    }

    /// Creates or updates a role.
    pub fn upsert_role(&self, role: Role) -> Result<(), RbacError> {
        self.role_repo.save(role)
    }

    /// Grants a permission to an existing role.
    pub fn grant_permission_to_role(
        &self,
        role_id: &str,
        permission: Permission,
    ) -> Result<(), RbacError> {
        let mut role = self
            .role_repo
            .find_by_id(role_id)?
            .ok_or_else(|| RbacError::RoleNotFound(role_id.to_string()))?;
        role.grant_permission(permission);
        self.role_repo.save(role)
    }

    /// Revokes a permission from an existing role.
    pub fn revoke_permission_from_role(
        &self,
        role_id: &str,
        permission: &Permission,
    ) -> Result<(), RbacError> {
        let mut role = self
            .role_repo
            .find_by_id(role_id)?
            .ok_or_else(|| RbacError::RoleNotFound(role_id.to_string()))?;
        role.revoke_permission(permission);
        self.role_repo.save(role)
    }

    /// Deletes a role by ID. Returns `true` if it existed.
    pub fn delete_role(&self, role_id: &str) -> Result<bool, RbacError> {
        self.role_repo.delete(role_id)
    }

    /// Registers a new menu item, validating parent existence and preventing cycles.
    pub fn create_menu_item(&self, item: MenuItem) -> Result<(), RbacError> {
        if self.menu_repo.find_by_id(item.id())?.is_some() {
            return Err(RbacError::DuplicateMenu(item.id().to_string()));
        }
        self.validate_menu_hierarchy(&item)?;
        self.menu_repo.save(item)
    }

    /// Creates or updates a menu item, validating parent existence and preventing cycles.
    pub fn upsert_menu_item(&self, item: MenuItem) -> Result<(), RbacError> {
        self.validate_menu_hierarchy(&item)?;
        self.menu_repo.save(item)
    }

    /// Deletes a menu item by ID. Returns `true` if it existed.
    pub fn delete_menu_item(&self, menu_id: &str) -> Result<bool, RbacError> {
        self.menu_repo.delete(menu_id)
    }

    /// Resolves all effective permissions for a subject (from assigned roles + direct permissions).
    pub fn effective_permissions(&self, subject: &Subject) -> Result<BTreeSet<Permission>, RbacError> {
        let mut permissions = subject.direct_permissions().clone();
        for role_id in subject.role_ids() {
            let role = self
                .role_repo
                .find_by_id(role_id)?
                .ok_or_else(|| RbacError::RoleNotFound(role_id.clone()))?;
            permissions.extend(role.permissions().iter().cloned());
        }
        Ok(permissions)
    }

    /// Checks whether a subject is authorized for the given permission.
    pub fn is_authorized(
        &self,
        subject: &Subject,
        required: &Permission,
    ) -> Result<bool, RbacError> {
        let granted = self.effective_permissions(subject)?;
        Ok(granted.iter().any(|p| p.grants(required)))
    }

    /// Builds the sorted, permission-filtered menu tree for the given subject using default options.
    pub fn get_visible_menu(&self, subject: &Subject) -> Result<Vec<MenuNode>, RbacError> {
        self.get_visible_menu_with_options(subject, MenuQueryOptions::default())
    }

    /// Builds the sorted, permission-filtered menu tree for the given subject with custom options.
    pub fn get_visible_menu_with_options(
        &self,
        subject: &Subject,
        options: MenuQueryOptions,
    ) -> Result<Vec<MenuNode>, RbacError> {
        let granted = self.effective_permissions(subject)?;
        let items = self.menu_repo.list()?;

        let mut children_map: HashMap<Option<String>, Vec<MenuItem>> = HashMap::new();
        for item in items {
            children_map
                .entry(item.parent_id().map(str::to_string))
                .or_default()
                .push(item);
        }

        for siblings in children_map.values_mut() {
            siblings.sort_by(|a, b| a.order().cmp(&b.order()).then_with(|| a.id().cmp(b.id())));
        }

        Ok(build_menu_nodes(None, &children_map, &granted, options))
    }

    fn validate_menu_hierarchy(&self, item: &MenuItem) -> Result<(), RbacError> {
        let Some(parent_id) = item.parent_id() else {
            return Ok(());
        };
        if parent_id == item.id() {
            return Err(RbacError::MenuCycleDetected(item.id().to_string()));
        }

        let mut visited = HashSet::new();
        visited.insert(item.id().to_string());

        let mut current_id = Some(parent_id.to_string());
        while let Some(id) = current_id {
            if !visited.insert(id.clone()) {
                return Err(RbacError::MenuCycleDetected(id));
            }
            let parent = self
                .menu_repo
                .find_by_id(&id)?
                .ok_or_else(|| RbacError::ParentMenuNotFound(id.clone()))?;
            current_id = parent.parent_id().map(str::to_string);
        }
        Ok(())
    }
}

fn build_menu_nodes(
    parent_id: Option<&str>,
    children_map: &HashMap<Option<String>, Vec<MenuItem>>,
    granted: &BTreeSet<Permission>,
    options: MenuQueryOptions,
) -> Vec<MenuNode> {
    let key = parent_id.map(str::to_string);
    let Some(items) = children_map.get(&key) else {
        return Vec::new();
    };

    let mut nodes = Vec::new();
    for item in items {
        if !options.include_hidden && item.is_hidden() {
            continue;
        }
        if !item.is_accessible_with(granted) {
            continue;
        }

        let children = build_menu_nodes(Some(item.id()), children_map, granted, options);
        if options.prune_empty_containers && item.path().is_none() && children.is_empty() {
            continue;
        }

        nodes.push(MenuNode::from_item(item, children));
    }
    nodes
}

