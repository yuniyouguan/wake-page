import { Briefcase, Folder, Globe, Heart, Palette, Wrench } from "@lucide/vue";

/** 分类外观存储稳定标识，不把图标组件或界面文案写入数据库。 */
export const categoryIcons = { wrench: Wrench, heart: Heart, palette: Palette, globe: Globe, folder: Folder, briefcase: Briefcase };
/** 卡片和管理器复用的主题色。 */
export const categoryColors = {
  blue: "#426bff", green: "#0b9d71", purple: "#8b5cf6", orange: "#e67b20", rose: "#e34e76", cyan: "#0799ba",
};
