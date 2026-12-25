import 'dotenv/config';

export const config = {
  port: Number(process.env.PORT ?? 8787),
  databaseUrl:
    process.env.DATABASE_URL ?? 'postgres://lunaclient:change_me_local_only@localhost:5432/lunaclient',
  jwtSecret: process.env.JWT_SECRET ?? 'dev-only-override-with-env-in-production-min-32-chars',
  corsOrigin: process.env.CORS_ORIGIN ?? 'http://localhost:1420',
  version: '0.1.0',
};
