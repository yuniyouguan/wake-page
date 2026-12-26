import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { i18n } from "@/i18n";

/** 静态预览的数据模型。示例端口仅供展示，不会连接本机服务。 */
export interface Site {
  /** 示例标识也用于查找随应用打包的预览图。 */
  id: string;
  /** 手动添加的名称，内置项目通过语言包提供名称。 */
  name?: string;
  /** 预览表单填写的文件夹，仅展示，不访问磁盘。 */
  folder?: string;
  /** 示例运行状态。 */
  running: boolean;
  /** 示例网站地址中的端口。 */
  port: number;
  /** 今日估算访客数。 */
  visitors: number;
  /** 今日浏览量。 */
  views: number;
}

/** 内置演示网站按最近使用时间排列。 */
const examples: Site[] = [
  { id: "alps", running: false, port: 5174, visitors: 8, views: 40 },
  { id: "ledger", running: true, port: 5173, visitors: 7, views: 35 },
  { id: "moodboard", running: false, port: 3000, visitors: 4, views: 25 },
  { id: "compress", running: true, port: 8080, visitors: 3, views: 18 },
  { id: "focus", running: false, port: 5175, visitors: 2, views: 12 },
  { id: "books", running: false, port: 5176, visitors: 1, views: 8 },
  { id: "weather", running: false, port: 5177, visitors: 1, views: 7 },
  { id: "notes", running: false, port: 5178, visitors: 1, views: 6 },
  { id: "music", running: false, port: 5179, visitors: 1, views: 5 },
  { id: "planner", running: false, port: 5180, visitors: 0, views: 0 },
  { id: "palette", running: false, port: 5181, visitors: 0, views: 0 },
  { id: "recipes", running: false, port: 5182, visitors: 0, views: 0 },
];

/** 切换语言时仅翻译示例名称，保留用户输入的原文。 */
export function siteName(site: Site): string {
  return site.name ?? i18n.global.t(`samples.${site.id}`);
}

/** 以当前操作作为弹窗状态，预览时直接携带对应的网站。 */
type SiteDialog = "add" | "added" | "search" | Site | null;

/** 工作台和网站库共享当前会话内的预览数据，刷新后恢复初始示例。 */
export const useSitesStore = defineStore("sites", () => {
  /** 最近使用的网站排在前面。 */
  const sites = ref(examples.map(site => ({ ...site })));
  /** 两个页面共用的运行中列表。 */
  const running = computed(() => sites.value.filter(site => site.running));
  /** 当前打开的弹窗。 */
  const dialog = ref<SiteDialog>(null);

  /** 仅在内存中预演添加流程，不读取文件或启动进程。 */
  function add(name: string, folder: string) {
    const index = sites.value.length + 1;
    sites.value.unshift({
      id: `local-${index}`, name, folder, port: 5200 + index,
      running: false, visitors: 0, views: 0,
    });
    // 数据先写入当前会话，表单再原位显示添加结果。
    dialog.value = "added";
  }

  /** 模拟启动并打开网站快照，同时更新最近使用的顺序。 */
  function open(site: Site) {
    site.running = true;
    sites.value = [site, ...sites.value.filter(item => item.id !== site.id)];
    dialog.value = site;
  }

  return { sites, running, dialog, add, open };
});
