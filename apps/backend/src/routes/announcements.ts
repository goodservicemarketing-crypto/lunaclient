import { Router } from 'express';
import { pool } from '../db.js';

export const announcementsRouter = Router();

announcementsRouter.get('/', async (_req, res, next) => {
  try {
    const result = await pool.query(
      `SELECT id, title, body, category, published_at
       FROM announcements
       ORDER BY published_at DESC
       LIMIT 20`
    );
    res.json(result.rows);
  } catch (err) {
    next(err);
  }
});
