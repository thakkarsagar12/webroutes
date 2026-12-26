import { createBrowserRouter } from 'react-router-dom';

export const router = isAdmin
  ? createBrowserRouter([{ path: '/admin', element: <Admin /> }])
  : createBrowserRouter([{ path: '/user', element: <User /> }]);
