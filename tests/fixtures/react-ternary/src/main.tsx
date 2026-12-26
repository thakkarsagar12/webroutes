import { createBrowserRouter, createHashRouter } from 'react-router-dom';

const routes = [
  { path: '/one', element: <One /> },
  { path: '/two', element: <Two /> },
];

export const router = cond ? createHashRouter(routes) : createBrowserRouter(routes);
