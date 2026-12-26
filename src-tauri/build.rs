/// 图标变更时重新生成 Windows 可执行文件中嵌入的图标资源。
fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");
    tauri_build::build()
}
