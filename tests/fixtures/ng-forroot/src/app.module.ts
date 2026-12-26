import { NgModule } from '@angular/core';
import { RouterModule, Routes } from '@angular/router';

const routes: Routes = [{ path: 'home', component: HomeComponent }];

@NgModule({
  imports: [
    StoreModule.forRoot({}),
    TranslateModule.forRoot({ x: 1 }),
    RouterModule.forRoot(routes),
  ],
})
export class AppModule {}
