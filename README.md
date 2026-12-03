# rust-rbac-menu

Library **Role-Based Access Control (RBAC)** dan **Dynamic Hierarchical Menu** berbasis Rust dengan arsitektur Clean Code.

---

## 🎯 Fungsi & Tujuan

`rust-rbac-menu` dirancang untuk mengelola hak akses pengguna (Role & Permission) sekaligus membangun struktur **tree menu dinamis** secara otomatis berdasarkan izin yang dimiliki pengguna.

Tujuan utama library ini:
- Memisahkan logika bisnis otorisasi & menu dari framework web maupun database (Clean Architecture).
- Menghindari duplikasi pengecekan hak akses saat merender menu navigasi (sidebar/navbar) bertingkat.
- Menyediakan fondasi yang aman (*type-safe*, validasi input, deteksi cycle hierarchy, dan *thread-safe*).

---

## 📝 Deskripsi & Arsitektur

Proyek ini dibangun dengan **Clean Architecture** tanpa dependensi eksternal (pure Rust `std`) dan terbagi menjadi 3 layer utama:

1. **Domain Layer (`src/domain/`)**
   - `Permission`: Value object permission dengan dukungan exact match (`"orders:read"`), prefix wildcard (`"articles:*"`), dan global wildcard (`"*"`).
   - `Role`: Entity yang mengelompokkan sekumpulan `Permission`.
   - `MenuItem` & `MenuNode`: Definisi item menu (hierarki `parent_id`, `order`, `path`, `icon`, `hidden`, serta `PermissionMatchMode::All` / `Any`) dan hasil tree `MenuNode`.
   - `Subject`: Aktor (user/service) yang memiliki daftar `role_ids` dan `direct_permissions`.
   - `RbacError`: Error domain dan storage yang eksplisit.
2. **Application Layer (`src/application/`)**
   - `ports`: Trait `RoleRepository` dan `MenuRepository` (Dependency Inversion Principle), sehingga mudah diganti dengan adapter database apa pun (PostgreSQL/SQLx, Diesel, SeaORM, Redis, dll).
   - `RbacMenuService`: Orkestrasi pembuatan role/menu, validasi parent, deteksi cycle pada hierarki menu, pengecekan otorisasi (`is_authorized`), dan penyusunan tree menu (`get_visible_menu`).
3. **Infrastructure Layer (`src/infrastructure/`)**
   - `InMemoryRoleRepository` & `InMemoryMenuRepository`: Implementasi repository in-memory yang *thread-safe* (`Send + Sync`) menggunakan `RwLock`.

---

## ✨ Fitur Utama

- **Permission Wildcard**: Mendukung `*` (superadmin) dan `<resource>:*` (contoh: `articles:*`).
- **Match Mode Fleksibel**: Mendukung `PermissionMatchMode::All` (wajib punya semua permission) dan `PermissionMatchMode::Any` (cukup salah satu).
- **Auto-Pruning Container**: Grup/folder menu (item tanpa `path`) otomatis disembunyikan jika tidak ada child yang dapat diakses user (`MenuQueryOptions::prune_empty_containers`).
- **Hidden Menu Control**: Item menu bertanda `hidden` dapat disembunyikan secara default atau ditampilkan via `MenuQueryOptions::include_hidden`.
- **Hierarchy Safety**: Menolak parent yang tidak ada (`ParentMenuNotFound`) dan mencegah circular reference (`MenuCycleDetected`).

---

## 🚀 Cara Penggunaan / Pemanggilan

### 1. Instalasi Package

**Via CLI (`cargo add`):**

```powershell
cargo add rbac-menu --git https://github.com/HumaCode/rust-rbac-menu.git --tag v0.1.0
```

**Atau tambahkan langsung ke `Cargo.toml`:**

```toml
[dependencies]
rbac-menu = { git = "https://github.com/HumaCode/rust-rbac-menu.git", tag = "v0.1.0" }
```

### 2. Contoh Pemanggilan di Kode Rust

```rust
use rbac_menu::prelude::*;

fn main() -> Result<(), RbacError> {
    // 1. Inisialisasi service dengan repository in-memory
    let service = RbacMenuService::new(
        InMemoryRoleRepository::new(),
        InMemoryMenuRepository::new(),
    );

    // 2. Daftarkan Role & Permission
    service.create_role(
        Role::new("admin", "Administrator")?
            .with_permissions([Permission::new("*")?]),
    )?;

    service.create_role(
        Role::new("staff", "Staff")?
            .with_permissions([
                Permission::new("dashboard:view")?,
                Permission::new("orders:read")?,
            ]),
    )?;

    // 3. Daftarkan Menu (flat -> otomatis disusun menjadi tree)
    service.create_menu_item(
        MenuItem::new("dashboard", "Dashboard")?
            .with_path("/dashboard")
            .with_order(1)
            .with_required_permissions([Permission::new("dashboard:view")?]),
    )?;

    // Container / group menu (tanpa path)
    service.create_menu_item(
        MenuItem::new("sales", "Sales")?
            .with_order(2),
    )?;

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

    // 4. Evaluasi otorisasi & ambil menu sesuai Subject
    let staff = Subject::new("user-budi")?.with_roles(["staff"]);

    let can_read_orders = service.is_authorized(&staff, &Permission::new("orders:read")?)?;
    println!("Boleh baca orders: {can_read_orders}");

    let visible_menu = service.get_visible_menu(&staff)?;
    for node in visible_menu {
        println!("- {} ({:?})", node.label, node.path);
        for child in node.children {
            println!("  - {} ({:?})", child.label, child.path);
        }
    }

    Ok(())
}
```

### 3. Opsi Query Menu Kustom

Gunakan `get_visible_menu_with_options` jika ingin mengatur perilaku `hidden` atau container kosong:

```rust
let menu = service.get_visible_menu_with_options(
    &staff,
    MenuQueryOptions {
        include_hidden: false,
        prune_empty_containers: true,
    },
)?;
```

---

## 🧪 Menjalankan Test & Contoh Demo

```powershell
# Menjalankan seluruh unit/integration tests
cargo test

# Menjalankan contoh program demo
cargo run --example demo
```
