import { createHashRouter } from 'react-router-dom';
import Home from './Home';

createHashRouter([{ path: '/hash', element: <Home /> }]);
