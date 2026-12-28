import type { categoryColors, categoryIcons } from "@/features/categories/appearance";
import { i18n } from "@/i18n";

/** 内置分类和自定义分类共用的记录。 */
export interface Category {
  /** 持久化标识，改名不会影响网站关联。 */
  id: string;
  /** 未改名时使用的翻译键。 */
  builtinKey: string | null;
  /** 用户名称原样保留。 */
  name: string | null;
  /** 图标颜色。 */
  color: keyof typeof categoryColors;
  /** 预设图标。 */
  icon: keyof typeof categoryIcons;
}

/** 只提交可编辑字段，新建时由原生端生成 ID。 */
export type CategoryDraft = Pick<Category, "icon" | "color"> & {
  /** 编辑时保留原分类标识。 */
  id?: string;
  /** 内置分类编辑时以当前语言的显示名为初值。 */
  name: string;
};

/** 未分类保留空外键，不能被编辑或删除。 */
export const uncategorized: Category = {
  id: "other", builtinKey: "other", name: null, icon: "globe", color: "blue",
};

/** 仅翻译系统预设名称。 */
export function categoryName(item: Category) {
  return item.name ?? i18n.global.t("categories." + item.builtinKey);
}
