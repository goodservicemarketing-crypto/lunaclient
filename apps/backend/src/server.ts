import http from 'node:http';
import express from 'express';
import cors from 'cors';
import helmet from 'helmet';
import rateLimit from 'express-rate-limit';
import { config } from './config.js';
import { errorHandler } from './middleware.js';
import { attachWebSocketServer } from './ws.js';
import { authRouter } from './routes/auth.js';
import { socialRouter } from './routes/social.js';
import { serversRouter } from './routes/servers.js';
import { announcementsRouter } from './routes/announcements.js';
import { cosmeticsRouter } from './routes/cosmetics.js';

const app = express();
app.use(helmet());
app.use(cors({ origin: config.corsOrigin, credentials: true }));
app.use(express.json({ limit: '256kb' }));
app.use(
  rateLimit({
    windowMs: 60_000,
    max: 120,
    standardHeaders: true,
    legacyHeaders: false,
  })
);

app.get('/health', (_req, res) => {
  res.json({ ok: true, service: 'lunaclient-backend', version: config.version });
});

app.use('/api/auth', authRouter);
app.use('/api/social', socialRouter);
app.use('/api/servers', serversRouter);
app.use('/api/announcements', announcementsRouter);
app.use('/api/cosmetics', cosmeticsRouter);

app.use(errorHandler);

const server = http.createServer(app);
attachWebSocketServer(server);

server.listen(config.port, () => {
  console.log(`LunaClient backend listening on http://localhost:${config.port}`);
});
