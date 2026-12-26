import { createRouter } from 'vue-router';
import { defineAsyncComponent } from 'vue';

createRouter({
  routes: [
    { path: '/about', component: defineAsyncComponent(() => import('../views/About.vue')) },
    {
      path: '/team',
      component: defineAsyncComponent({ loader: () => import('../views/Team.vue'), delay: 100 }),
    },
  ],
});
