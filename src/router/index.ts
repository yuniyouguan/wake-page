import { createRouter, createWebHashHistory, type RouteRecordRaw } from "vue-router";
import HomeView from "@/views/HomeView.vue";

/** 应用页面的路由表。 */
const routes: RouteRecordRaw[] = [
  { path: "/", name: "home", component: HomeView },
  { path: "/sites", name: "sites", component: () => import("@/views/SitesView.vue") },
  { path: "/settings", name: "settings", component: () => import("@/views/SettingsView.vue") },
];

/** 桌面端使用哈希路由，刷新页面时仍由应用入口加载。 */
export const router = createRouter({
  history: createWebHashHistory(),
  routes,
});
