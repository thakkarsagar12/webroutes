import { createRouter } from 'vue-router';
import { defineAsyncComponent } from 'vue';

const Reports = defineAsyncComponent(() => import('../views/Reports.vue'));
const Audit = () => import('../views/Audit.vue');

createRouter({
  routes: [
    { path: '/reports', component: Reports },
    { path: '/audit', component: Audit },
  ],
});
