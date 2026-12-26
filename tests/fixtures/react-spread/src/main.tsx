import { createBrowserRouter } from 'react-router-dom';
import { extra } from 'some-package';

createBrowserRouter([
  {
    path: '/app',
    element: <Layout />,
    children: [
      { ...extra, element: <Secret /> },
      { ...extra, path: 'known', element: <Known /> },
    ],
  },
]);

const Pages = (props) => (
  <Routes>
    <Route path="/jsx" element={<Layout />}>
      <Route {...props} element={<Page />} />
      <Route {...props} path="known" element={<Known />} />
    </Route>
  </Routes>
);
