import { createRouter, createWebHistory } from 'vue-router';
import Home from '../views/Home.vue';
import { requireAuth } from './guards';

export default createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', component: Home },
    { path: '/about', component: () => import('../views/About.vue') },
    {
      path: '/account',
      beforeEnter: requireAuth,
      children: [{ path: 'settings', component: () => import('../views/Settings.vue') }],
    },
    { path: '/old', redirect: '/about' },
    { path: '/:pathMatch(.*)*', component: () => import('../views/NotFound.vue') },
  ],
});
