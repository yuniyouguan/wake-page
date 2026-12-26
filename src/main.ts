import { createPinia } from "pinia";
import { createApp } from "vue";
import App from "@/App.vue";
import { i18n } from "@/i18n";
import { router } from "@/router";
import "@/assets/style.css";

/** 唤页的 Vue 应用实例，挂载前统一注册全局插件。 */
const app = createApp(App);

app.use(createPinia());
app.use(i18n);
app.use(router);

app.mount("#app");
