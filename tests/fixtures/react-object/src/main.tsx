import React, { lazy, Suspense } from 'react';
import { createBrowserRouter } from 'react-router-dom';
import Home from './Home';
import Layout from './Layout';

const Dash = lazy(() => import('./Dash'));
const Stats = React.lazy(() => import('./Stats'));

export const router = createBrowserRouter([
  { path: '/', element: <Home /> },
  { path: '/component', Component: Home },
  { path: '/settings', lazy: () => import('./pages/Settings') },
  { path: '/dash', element: <Dash /> },
  { path: '/stats', element: <Stats /> },
  { path: '/wrapped', element: <Suspense fallback={<p>wait</p>}><Dash /></Suspense> },
  {
    path: '/app',
    element: <Layout />,
    children: [
      { index: true, element: <Home /> },
      { path: 'users', element: <Users /> },
      { path: '/app/abs', element: <Abs /> },
    ],
  },
  { element: <Shell />, children: [{ path: 'inside', element: <Inside /> }] },
  { path: '*', element: <Missing /> },
]);
