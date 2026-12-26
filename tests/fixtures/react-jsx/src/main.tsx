import { lazy, Suspense } from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';

const Dash = lazy(() => import('./Dash'));

export function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="a" element={<A />}>
          <Route index element={<B />} />
          <Route path="dash" element={<Suspense fallback={<p>wait</p>}><Dash /></Suspense>} />
        </Route>
        <>
          <Route path="settings" lazy={() => import('./Settings')} />
          <Route path="old" element={<Navigate to="/a" />} />
        </>
        <Route path="*" element={<Missing />} />
      </Routes>
    </BrowserRouter>
  );
}
