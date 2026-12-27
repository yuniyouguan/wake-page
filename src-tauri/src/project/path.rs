//! 检测入口与 HTTP 请求使用相同的项目边界。

use std::path::{Component, Path, PathBuf};

/// 排除设备路径、父级目录、隐藏文件和逃出项目目录的符号链接。只返回已存在的常规文件。
pub fn resource(root: &Path, relative: &str) -> Option<PathBuf> {
    let path = Path::new(relative);
    if relative.contains([':', '\0']) || path.components().any(|part| {
        !matches!(part, Component::Normal(name) if !name.to_string_lossy().starts_with('.'))
    }) {
        return None;
    }
    let file = root.join(path);
    let real = dunce::canonicalize(&file).ok()?;
    if !real.starts_with(root) || !real.is_file() || file.is_symlink() {
        return None;
    }
    Some(real)
}
