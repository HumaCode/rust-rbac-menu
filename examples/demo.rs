use rbac_menu::prelude::*;

fn print_tree(nodes: &[MenuNode], depth: usize) {
    for node in nodes {
        let indent = "  ".repeat(depth);
        let path = node.path.as_deref().unwrap_or("<group>");
        println!("{indent}- {} ({path})", node.label);
        print_tree(&node.children, depth + 1);
    }
}

fn main() -> Result<(), RbacError> {
    let service = RbacMenuService::new(
        InMemoryRoleRepository::new(),
        InMemoryMenuRepository::new(),
    );

    // 1. Define roles
    service.create_role(
        Role::new("admin", "Administrator")?
            .with_permissions([Permission::new("*")?]),
    )?;
    service.create_role(
        Role::new("staff", "Staff")?
            .with_permissions([Permission::new("dashboard:view")?, Permission::new("orders:read")?]),
    )?;

    // 2. Define menu hierarchy
    service.create_menu_item(
        MenuItem::new("dashboard", "Dashboard")?
            .with_path("/dashboard")
            .with_order(1)
            .with_required_permissions([Permission::new("dashboard:view")?]),
    )?;
    service.create_menu_item(MenuItem::new("sales", "Sales")?.with_order(2))?;
    service.create_menu_item(
        MenuItem::new("orders", "Orders")?
            .with_parent("sales")
            .with_path("/sales/orders")
            .with_order(1)
            .with_required_permissions([Permission::new("orders:read")?]),
    )?;
    service.create_menu_item(
        MenuItem::new("admin-panel", "Admin Panel")?
            .with_path("/admin")
            .with_order(3)
            .with_required_permissions([Permission::new("system:manage")?]),
    )?;

    // 3. Resolve menus per subject
    for (name, role) in [("Budi (staff)", "staff"), ("Sari (admin)", "admin")] {
        let subject = Subject::new(name)?.with_roles([role]);
        let menu = service.get_visible_menu(&subject)?;
        println!("Menu for {name}:");
        print_tree(&menu, 1);
        println!();
    }

    Ok(())
}

