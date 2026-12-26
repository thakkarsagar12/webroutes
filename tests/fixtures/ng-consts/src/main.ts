import { provideRouter } from '@angular/router';
import { ABOUT, HELP, paths } from './paths';

const { create } = paths.admin.sub;

provideRouter([
  { path: ABOUT, component: AboutComponent },
  { path: HELP, component: HelpComponent },
  {
    path: paths.admin.path,
    component: AdminComponent,
    children: [
      { path: '', component: DashboardComponent },
      { path: paths.admin.sub.users.path, component: UsersComponent },
      { path: create.path, component: CreateComponent },
    ],
  },
]);
