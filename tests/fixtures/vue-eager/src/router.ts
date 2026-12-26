import { createRouter } from 'vue-router';
import Home from '../views/Home.vue';

const Plain = { template: '<p/>' };

createRouter({
  routes: [
    { path: '/', component: Home },
    { path: '/plain', component: Plain },
  ],
});
