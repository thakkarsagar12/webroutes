import { NgModule } from '@angular/core';
import { RouterModule } from '@angular/router';

@NgModule({ imports: [RouterModule.forChild([{ path: 'users', component: UsersComponent }])] })
export default class AdminModule {}
