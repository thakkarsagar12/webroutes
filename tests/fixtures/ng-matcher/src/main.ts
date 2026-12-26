import { provideRouter } from '@angular/router';

provideRouter([
  { path: 'admin', children: [{ matcher: someMatcher, component: UsersComponent }] },
]);
