import { provideRouter } from '@angular/router';

provideRouter([
  { path: 'a', component: AComponent, children: [{ path: '', component: BComponent }] },
]);
