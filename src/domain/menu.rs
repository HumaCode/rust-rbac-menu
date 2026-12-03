use crate::domain::error::RbacError;
use crate::domain::permission::Permission;
use std::collections::BTreeSet;

/// Determines how multiple required permissions on a menu item are evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PermissionMatchMode {
    /// Subject must have all required permissions.
    #[default]
    All,
    /// Subject must have at least one of the required permissions.
    Any,
}

/// A flat menu definition stored in a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    id: String,
    label: String,
    path: Option<String>,
    icon: Option<String>,
    order: i32,
    parent_id: Option<String>,
    required_permissions: BTreeSet<Permission>,
    match_mode: PermissionMatchMode,
    hidden: bool,
}

impl MenuItem {
    /// Creates a new `MenuItem` with a non-empty `id` and `label`.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Result<Self, RbacError> {
        let id = id.into();
        let label = label.into();
        if id.trim().is_empty() {
            return Err(RbacError::InvalidInput("menu id cannot be empty".into()));
        }
        if label.trim().is_empty() {
            return Err(RbacError::InvalidInput("menu label cannot be empty".into()));
        }
        Ok(Self {
            id,
            label,
            path: None,
            icon: None,
            order: 0,
            parent_id: None,
            required_permissions: BTreeSet::new(),
            match_mode: PermissionMatchMode::All,
            hidden: false,
        })
    }

    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn with_order(mut self, order: i32) -> Self {
        self.order = order;
        self
    }

    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    pub fn with_required_permissions<I>(mut self, permissions: I) -> Self
    where
        I: IntoIterator<Item = Permission>,
    {
        self.required_permissions.extend(permissions);
        self
    }

    pub fn with_match_mode(mut self, mode: PermissionMatchMode) -> Self {
        self.match_mode = mode;
        self
    }

    pub fn with_hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    pub fn icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    pub fn order(&self) -> i32 {
        self.order
    }

    pub fn parent_id(&self) -> Option<&str> {
        self.parent_id.as_deref()
    }

    pub fn required_permissions(&self) -> &BTreeSet<Permission> {
        &self.required_permissions
    }

    pub fn match_mode(&self) -> PermissionMatchMode {
        self.match_mode
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Evaluates whether a set of granted permissions satisfies this menu item's requirements.
    pub fn is_accessible_with(&self, granted: &BTreeSet<Permission>) -> bool {
        if self.required_permissions.is_empty() {
            return true;
        }
        let has_perm = |req: &Permission| granted.iter().any(|g| g.grants(req));
        match self.match_mode {
            PermissionMatchMode::All => self.required_permissions.iter().all(has_perm),
            PermissionMatchMode::Any => self.required_permissions.iter().any(has_perm),
        }
    }
}

/// A resolved hierarchical menu node returned for a subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuNode {
    pub id: String,
    pub label: String,
    pub path: Option<String>,
    pub icon: Option<String>,
    pub order: i32,
    pub children: Vec<MenuNode>,
}

impl MenuNode {
    pub fn from_item(item: &MenuItem, children: Vec<MenuNode>) -> Self {
        Self {
            id: item.id().to_string(),
            label: item.label().to_string(),
            path: item.path().map(str::to_string),
            icon: item.icon().map(str::to_string),
            order: item.order(),
            children,
        }
    }
}

