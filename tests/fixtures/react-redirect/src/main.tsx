import { createBrowserRouter, Navigate, redirect } from 'react-router-dom';

createBrowserRouter([
  { path: '/short', loader: () => redirect('/new') },
  {
    path: '/block',
    loader: () => {
      return redirect('/new');
    },
  },
  { path: '/nav', element: <Navigate to="/new" /> },
  {
    path: '/guarded',
    loader: ({ context }) => {
      if (!context.user) {
        return redirect('/login');
      }
      return null;
    },
    element: <Guarded />,
  },
]);
