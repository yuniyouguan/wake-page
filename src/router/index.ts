import { createRouter, createWebHashHistory, type RouteRecordRaw } from "vue-router";
import HomeView from "@/views/HomeView.vue";
import SettingsView from "@/views/SettingsView.vue";
import SitesView from "@/views/SitesView.vue";

/** 应用页面的路由表。 */
const routes: RouteRecordRaw[] = [
  { path: "/", name: "home", component: HomeView },
  { path: "/sites", name: "sites", component: SitesView },
  { path: "/settings", name: "settings", component: SettingsView },
];

/** 桌面端使用哈希路由，刷新页面时仍由应用入口加载。 */
export const router = createRouter({
  history: createWebHashHistory(),
  routes,
});
