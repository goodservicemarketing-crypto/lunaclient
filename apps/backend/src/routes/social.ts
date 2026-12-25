import { Router } from 'express';
import { z } from 'zod';
import { pool } from '../db.js';
import { AuthedRequest, requireAuth } from '../middleware.js';

export const socialRouter = Router();
socialRouter.use(requireAuth);

socialRouter.get('/friends', async (req: AuthedRequest, res, next) => {
  try {
    const result = await pool.query(
      `SELECT u.id, u.username, u.privacy_online_status, u.privacy_share_server
       FROM friendships f
       JOIN users u ON u.id = f.friend_id
       WHERE f.user_id = $1
       ORDER BY u.username ASC`,
      [req.auth!.userId]
    );
    res.json(result.rows.map((r) => ({ ...r, status: 'offline' })));
  } catch (err) {
    next(err);
  }
});

socialRouter.post('/requests', async (req: AuthedRequest, res, next) => {
  try {
    const parsed = z.object({ username: z.string().min(3).max(32) }).safeParse(req.body);
    if (!parsed.success) {
      res.status(400).json({ error: 'Valid username required' });
      return;
    }
    const target = await pool.query(`SELECT id FROM users WHERE username = $1`, [parsed.data.username]);
    if (target.rows.length === 0) {
      res.status(404).json({ error: 'User not found' });
      return;
    }
    const receiverId = target.rows[0].id;
    if (receiverId === req.auth!.userId) {
      res.status(400).json({ error: 'Cannot add yourself' });
      return;
    }
    const inserted = await pool.query(
      `INSERT INTO friend_requests (sender_id, receiver_id)
       VALUES ($1, $2)
       ON CONFLICT (sender_id, receiver_id) DO NOTHING
       RETURNING id, status, created_at`,
      [req.auth!.userId, receiverId]
    );
    res.status(201).json(inserted.rows[0] ?? { status: 'already_sent' });
  } catch (err) {
    next(err);
  }
});

socialRouter.post('/reports', async (req: AuthedRequest, res, next) => {
  try {
    const schema = z.object({
      target_type: z.enum(['user', 'server', 'message']),
      target_id: z.string().uuid(),
      reason: z.string().min(5).max(500),
    });
    const parsed = schema.safeParse(req.body);
    if (!parsed.success) {
      res.status(400).json({ error: parsed.error.flatten() });
      return;
    }
    const result = await pool.query(
      `INSERT INTO reports (reporter_id, target_type, target_id, reason)
       VALUES ($1, $2, $3, $4)
       RETURNING id, status, created_at`,
      [req.auth!.userId, parsed.data.target_type, parsed.data.target_id, parsed.data.reason]
    );
    res.status(201).json(result.rows[0]);
  } catch (err) {
    next(err);
  }
});
