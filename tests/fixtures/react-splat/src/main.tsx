import { createBrowserRouter } from 'react-router-dom';

createBrowserRouter([
  {
    path: '/*',
    element: <Shell />,
    children: [
      { path: 'video', element: <Video /> },
      { path: '*', element: <Missing /> },
    ],
  },
  {
    path: 'files/*',
    element: <Files />,
    children: [
      { index: true, element: <FileList /> },
      { path: 'edit', element: <Edit /> },
    ],
  },
]);
