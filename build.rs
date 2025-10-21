fn main() {
    // 在 Windows 上设置 PostgreSQL 库路径
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rustc-link-search=native=C:\\Program Files\\PostgreSQL\\18\\lib");
        println!("cargo:rustc-link-lib=libpq");
    }
}