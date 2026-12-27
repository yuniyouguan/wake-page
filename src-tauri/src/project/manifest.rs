//! 可选的可移植项目说明，只读取静态网站需要的配置，忽略任何授权字段。

use crate::error::{Issue, Result};
use serde::Deserialize;
use std::{fs, io, path::Path};

/// 非法项目说明应指明修复位置。
const INVALID: Issue = Issue::new(
    "INVALID_MANIFEST",
    "请检查 wakepage.json 的格式、版本和运行类型。",
);

/// 入口只能是项目目录内的相对路径，不能从配置开启局域网访问。
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// 目前仅接受第一版格式。
    version: Option<u32>,
    /// 建议的显示名称。
    pub name: Option<String>,
    /// 建议的分类标识。
    pub category: Option<String>,
    /// 导入时的默认入口。
    pub entry: Option<String>,
    /// 首选打开方式。
    pub open_mode: Option<String>,
    /// 首版只读静态类型。
    runtime: Option<Runtime>,
}

/// 只解析运行方式，不读取脚本与环境变量。
#[derive(Deserialize)]
struct Runtime {
    /// 静态网站固定为 static。
    r#type: String,
}

/// 单文件选择不调用这里，防止相邻的配置改变授权范围。
pub fn read(root: &Path) -> Result<Manifest> {
    let path = root.join("wakepage.json");
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Manifest::default()),
        Ok(info) if info.is_file() => {}
        _ => return Err(INVALID),
    }
    let file = fs::File::open(path).map_err(|_| INVALID)?;
    let config: Manifest =
        serde_json::from_reader(io::BufReader::new(file)).map_err(|_| INVALID)?;
    if config.version.is_some_and(|v| v != 1)
        || config
            .runtime
            .as_ref()
            .is_some_and(|r| r.r#type != super::STATIC_DRIVER)
    {
        return Err(INVALID);
    }
    Ok(config)
}
