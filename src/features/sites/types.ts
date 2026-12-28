import type { Category } from "@/features/categories/model";
import type { Live } from "@/features/runtime/types";

/** 服务配置独立于网站名称和实时状态，停止后仍保留。 */
export interface SiteService {
  key: string;
  driver: "static";
  /** 文件模式只允许读取入口本身。 */
  scope: "file" | "directory";
  /** 保留端口以维持浏览器的本地存储来源。 */
  port: number;
  /** 绑定 0.0.0.0 允许同一局域网设备访问。 */
  allowLan: boolean;
  /** 请求头读取超时，单位为秒。 */
  headerTimeoutSeconds: number;
  /** 静态服务允许的总连接数。 */
  maxConnections: number;
  /** 单个 IP 允许的并发连接数。 */
  maxConnectionsPerPeer: number;
}

/** 持久化网站信息，由原生端从网站和主服务配置组装。 */
export interface SiteConfig {
  /** 同一网站在重命名、移动和重启时保持不变。 */
  id: string;
  /** 实际保存的网站名。 */
  name: string;
  /** 规范化后的项目目录。 */
  folder: string;
  /** 相对于项目目录的 HTML 入口。 */
  entry: string;
  /** 分类 ID 或虚拟的 other。 */
  category: string;
  service: SiteService;
  /** 默认浏览器。 */
  openMode: "browser";
  /** 快速启动的收藏顺序，未收藏时为空。 */
  favoriteOrder: number | null;
  /** 成功打开浏览器的时间。 */
  lastUsed: number | null;
  /** 首次登记时间。 */
  createdAt: number;
}

/** 列表只需要配置、实时状态和封面版本。访问与日志单独读取。 */
export interface Site extends SiteConfig {
  live: Live;
  /** 最近一次成功写入封面的时间。 */
  cover: number | null;
}

/** 站点与分类作为一个界面快照更新。 */
export interface Snapshot {
  /** 最近使用在前，未使用的网站按登记时间排列。 */
  sites: Site[];
  /** 用户定义的顺序。 */
  categories: Category[];
}

/** 新建只需选择路径，其余字段可使用检测结果。 */
export interface ImportSite {
  /** 保留用户最初选取的文件或目录，避免扩大访问范围。 */
  path: string;
  /** 自定义显示名。 */
  name: string;
  /** 用户选择的分类。 */
  category: string;
  /** 默认交给系统分配。 */
  port?: number;
  /** 是否允许局域网访问，默认关闭。 */
  allowLan?: boolean;
  headerTimeoutSeconds?: number;
  maxConnections?: number;
  maxConnectionsPerPeer?: number;
}

/** 只读检测结果，不含登记后的端口、收藏与运行状态。 */
export type Project = Pick<SiteConfig, "name" | "entry"> & Pick<SiteService, "scope" | "driver"> & {
  /** 规范化的项目目录，不能替换用户最初选择的路径。 */
  root: string;
  /** 项目配置文件建议的分类。 */
  category: string | null;
};

/** 重复导入复用已有配置。 */
export interface Imported {
  /** 实际入库的网站，名称可能与输入不同。 */
  site: SiteConfig;
  /** 新建和复用时显示不同的结果。 */
  created: boolean;
}

/** 修改时仅传递可编辑字段，避免旧的表单覆盖新的运行状态。 */
export type SiteSettingsDraft = Pick<SiteConfig, "id" | "name" | "category"> & {
  /** 仅提交实际变更的端口。 */
  port?: number;
  /** 仅在重新选择入口时提交。 */
  path?: string;
  /** 仅在用户切换局域网访问时传入。 */
  allowLan?: boolean;
  headerTimeoutSeconds?: number;
  maxConnections?: number;
  maxConnectionsPerPeer?: number;
};

/** 运行中的静态服务网络配置，桌面端和 MCP 共用同一组字段。 */
export type SiteServiceOptions = Pick<SiteService, "allowLan" | "headerTimeoutSeconds" | "maxConnections" | "maxConnectionsPerPeer">;
