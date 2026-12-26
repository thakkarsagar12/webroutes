import { provideRouter } from '@angular/router';

const modernRoutes = [{ path: 'modern', component: ModernComponent }];
const legacyRoutes = [{ path: 'legacy', component: LegacyComponent }];

provideRouter([...(flag ? modernRoutes : legacyRoutes)]);
