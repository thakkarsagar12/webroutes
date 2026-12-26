export const ABOUT = 'about';
export const HELP = `help`;

export const paths = {
  admin: {
    path: 'admin',
    sub: {
      users: { path: 'users' },
      create: { path: 'create' },
    },
  },
} as const;
