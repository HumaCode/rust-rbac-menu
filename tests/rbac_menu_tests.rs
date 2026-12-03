use rbac_menu::prelude::*;

fn build_service() -> RbacMenuService<InMemoryRoleRepository, InMemoryMenuRepository> {
    let service = RbacMenuService::new(
        InMemoryRoleRepository::new(),
        InMemoryMenuRepository::new(),
    );

    let admin_role = Role::new("admin", "Administrator")
        .unwrap()
        .with_permissions([Permission::new("*").unwrap()]);

    let editor_role = Role::new("editor", "Content Editor")
        .unwrap()
        .with_permissions([
            Permission::new("dashboard:view").unwrap(),
            Permission::new("articles:*").unwrap(),
        ]);

    let viewer_role = Role::new("viewer", "Viewer")
        .unwrap()
        .with_permissions([Permission::new("dashboard:view").unwrap()]);

    service.create_role(admin_role).unwrap();
    service.create_role(editor_role).unwrap();
    service.create_role(viewer_role).unwrap();

    // Public item (no required permissions)
    service
        .create_menu_item(
            MenuItem::new("home", "Home")
                .unwrap()
                .with_path("/")
                .with_order(1),
        )
        .unwrap();

    // Dashboard (requires dashboard:view)
    service
        .create_menu_item(
            MenuItem::new("dashboard", "Dashboard")
                .unwrap()
                .with_path("/dashboard")
                .with_order(2)
                .with_required_permissions([Permission::new("dashboard:view").unwrap()]),
        )
        .unwrap();

    // Content container (no path, pruned if no children are visible)
    service
        .create_menu_item(
            MenuItem::new("content", "Content")
                .unwrap()
                .with_order(3),
        )
        .unwrap();

    service
        .create_menu_item(
            MenuItem::new("articles", "Articles")
                .unwrap()
                .with_parent("content")
                .with_path("/content/articles")
                .with_order(1)
                .with_required_permissions([Permission::new("articles:read").unwrap()]),
        )
        .unwrap();

    service
        .create_menu_item(
            MenuItem::new("articles-publish", "Publish Queue")
                .unwrap()
                .with_parent("content")
                .with_path("/content/publish")
                .with_order(2)
                .with_required_permissions([
                    Permission::new("articles:read").unwrap(),
                    Permission::new("articles:publish").unwrap(),
                ])
                .with_match_mode(PermissionMatchMode::All),
        )
        .unwrap();

    // Settings container + admin-only child
    service
        .create_menu_item(
            MenuItem::new("settings", "Settings")
                .unwrap()
                .with_order(4),
        )
        .unwrap();

    service
        .create_menu_item(
            MenuItem::new("users", "User Management")
                .unwrap()
                .with_parent("settings")
                .with_path("/settings/users")
                .with_order(1)
                .with_required_permissions([Permission::new("users:manage").unwrap()]),
        )
        .unwrap();

    // Hidden menu item
    service
        .create_menu_item(
            MenuItem::new("internal-debug", "Internal Debug")
                .unwrap()
                .with_path("/debug")
                .with_order(99)
                .with_hidden(true),
        )
        .unwrap();

    service
}

#[test]
fn permission_wildcard_matching() {
    let all = Permission::new("*").unwrap();
    let prefix = Permission::new("articles:*").unwrap();
    let exact = Permission::new("articles:read").unwrap();
    let other = Permission::new("users:read").unwrap();
    let similar_prefix = Permission::new("articles_v2:read").unwrap();

    assert!(all.grants(&exact));
    assert!(all.grants(&other));
    assert!(prefix.grants(&exact));
    assert!(!prefix.grants(&other));
    assert!(!prefix.grants(&similar_prefix));
    assert!(exact.grants(&exact));
    assert!(!exact.grants(&other));
}

#[test]
fn viewer_sees_only_public_and_dashboard_and_empty_containers_are_pruned() {
    let service = build_service();
    let viewer = Subject::new("user-1").unwrap().with_roles(["viewer"]);

    let menu = service.get_visible_menu(&viewer).unwrap();
    let ids: Vec<&str> = menu.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, vec!["home", "dashboard"]);
}

#[test]
fn editor_sees_content_group_with_wildcard_permissions() {
    let service = build_service();
    let editor = Subject::new("user-2").unwrap().with_roles(["editor"]);

    let menu = service.get_visible_menu(&editor).unwrap();
    let ids: Vec<&str> = menu.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, vec!["home", "dashboard", "content"]);

    let content = &menu[2];
    let child_ids: Vec<&str> = content.children.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(child_ids, vec!["articles", "articles-publish"]);
}

#[test]
fn admin_sees_all_non_hidden_menus() {
    let service = build_service();
    let admin = Subject::new("root").unwrap().with_roles(["admin"]);

    let menu = service.get_visible_menu(&admin).unwrap();
    let ids: Vec<&str> = menu.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, vec!["home", "dashboard", "content", "settings"]);
    assert_eq!(menu[3].children[0].id, "users");
}

#[test]
fn hidden_menus_respect_query_options() {
    let service = build_service();
    let admin = Subject::new("root").unwrap().with_roles(["admin"]);

    let menu = service
        .get_visible_menu_with_options(
            &admin,
            MenuQueryOptions {
                include_hidden: true,
                prune_empty_containers: true,
            },
        )
        .unwrap();

    assert!(menu.iter().any(|n| n.id == "internal-debug"));
}

#[test]
fn direct_permissions_and_any_match_mode_work() {
    let service = build_service();
    service
        .create_menu_item(
            MenuItem::new("reports", "Reports")
                .unwrap()
                .with_path("/reports")
                .with_order(5)
                .with_required_permissions([
                    Permission::new("reports:finance").unwrap(),
                    Permission::new("reports:ops").unwrap(),
                ])
                .with_match_mode(PermissionMatchMode::Any),
        )
        .unwrap();

    let ops_user = Subject::new("ops-1")
        .unwrap()
        .with_direct_permissions([Permission::new("reports:ops").unwrap()]);

    assert!(service
        .is_authorized(&ops_user, &Permission::new("reports:ops").unwrap())
        .unwrap());
    let menu = service.get_visible_menu(&ops_user).unwrap();
    assert!(menu.iter().any(|n| n.id == "reports"));
}

#[test]
fn rejects_missing_parent_and_cycles() {
    let service = build_service();

    let missing_parent = MenuItem::new("orphan", "Orphan")
        .unwrap()
        .with_parent("does-not-exist");
    assert_eq!(
        service.create_menu_item(missing_parent),
        Err(RbacError::ParentMenuNotFound("does-not-exist".into()))
    );

    let self_cycle = MenuItem::new("self-loop", "Self Loop")
        .unwrap()
        .with_parent("self-loop");
    assert_eq!(
        service.create_menu_item(self_cycle),
        Err(RbacError::MenuCycleDetected("self-loop".into()))
    );

    // Upserting "content" to have parent "articles" creates a 2-node cycle.
    let two_node_cycle = MenuItem::new("content", "Content")
        .unwrap()
        .with_parent("articles");
    assert_eq!(
        service.upsert_menu_item(two_node_cycle),
        Err(RbacError::MenuCycleDetected("content".into()))
    );
}

#[test]
fn unknown_role_returns_error() {
    let service = build_service();
    let ghost = Subject::new("ghost").unwrap().with_roles(["nonexistent"]);

    assert_eq!(
        service.get_visible_menu(&ghost),
        Err(RbacError::RoleNotFound("nonexistent".into()))
    );
}

