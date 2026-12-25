import http from 'node:http';
import { WebSocket, WebSocketServer } from 'ws';
import { verifyToken } from './auth.js';

interface PresenceClient {
  userId: string;
  username: string;
  ws: WebSocket;
  status: 'online' | 'playing';
  currentServer?: string;
}

const clients = new Map<string, Set<PresenceClient>>();

export function broadcastToUsers(userIds: string[], event: Record<string, unknown>): void {
  const payload = JSON.stringify(event);
  for (const uid of userIds) {
    const set = clients.get(uid);
    if (!set) continue;
    for (const client of set) {
      if (client.ws.readyState === WebSocket.OPEN) {
        client.ws.send(payload);
      }
    }
  }
}

export function attachWebSocketServer(server: http.Server): WebSocketServer {
  const wss = new WebSocketServer({ server, path: '/ws' });

  wss.on('connection', (ws, req) => {
    const url = new URL(req.url ?? '/ws', 'http://localhost');
    const token = url.searchParams.get('token');
    if (!token) {
      ws.close(4001, 'Missing auth token');
      return;
    }

    let auth;
    try {
      auth = verifyToken(token);
    } catch {
      ws.close(4002, 'Invalid token');
      return;
    }

    const entry: PresenceClient = {
      userId: auth.userId,
      username: auth.username,
      ws,
      status: 'online',
    };

    const userSet = clients.get(auth.userId) ?? new Set<PresenceClient>();
    userSet.add(entry);
    clients.set(auth.userId, userSet);

    ws.send(JSON.stringify({ type: 'connected', userId: auth.userId }));

    ws.on('message', (raw) => {
      try {
        const msg = JSON.parse(raw.toString()) as { type?: string; status?: 'online' | 'playing'; server?: string };
        if (msg.type === 'presence' && (msg.status === 'online' || msg.status === 'playing')) {
          entry.status = msg.status;
          entry.currentServer = msg.server;
        }
      } catch {
        // Ignore malformed packets
      }
    });

    ws.on('close', () => {
      const set = clients.get(auth.userId);
      if (!set) return;
      set.delete(entry);
      if (set.size === 0) clients.delete(auth.userId);
    });
  });

  return wss;
}
