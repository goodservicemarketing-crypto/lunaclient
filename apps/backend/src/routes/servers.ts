import { Router } from 'express';
import { z } from 'zod';
import { pool } from '../db.js';
import { AuthedRequest, requireAuth } from '../middleware.js';

export const serversRouter = Router();

serversRouter.get('/', async (req, res, next) => {
  try {
    const gamemode = typeof req.query.gamemode === 'string' ? req.query.gamemode : null;
    const result = gamemode
      ? await pool.query(
          `SELECT id, name, address, description, gamemode, mc_version, verified_online, online_players, max_players
           FROM servers WHERE is_public = TRUE AND gamemode = $1 ORDER BY created_at DESC LIMIT 50`,
          [gamemode]
        )
      : await pool.query(
          `SELECT id, name, address, description, gamemode, mc_version, verified_online, online_players, max_players
           FROM servers WHERE is_public = TRUE ORDER BY created_at DESC LIMIT 50`
        );
    res.json(result.rows);
  } catch (err) {
    next(err);
  }
});

serversRouter.post('/', requireAuth, async (req: AuthedRequest, res, next) => {
  try {
    const schema = z.object({
      name: z.string().min(2).max(80),
      address: z.string().min(3).max(255),
      description: z.string().max(1000).default(''),
      gamemode: z.string().max(40).default('survival'),
      mc_version: z.string().max(32).default('1.21.4'),
    });
    const parsed = schema.safeParse(req.body);
    if (!parsed.success) {
      res.status(400).json({ error: parsed.error.flatten() });
      return;
    }
    const { name, address, description, gamemode, mc_version } = parsed.data;
    const result = await pool.query(
      `INSERT INTO servers (owner_id, name, address, description, gamemode, mc_version)
       VALUES ($1, $2, $3, $4, $5, $6)
       RETURNING id, name, address, description, gamemode, mc_version, verified_online`,
      [req.auth!.userId, name, address, description, gamemode, mc_version]
    );
    res.status(201).json(result.rows[0]);
  } catch (err) {
    next(err);
  }
});
