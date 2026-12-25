import { Router } from 'express';
import { pool } from '../db.js';
import { AuthedRequest, requireAuth } from '../middleware.js';

export const cosmeticsRouter = Router();

cosmeticsRouter.get('/', async (_req, res, next) => {
  try {
    const result = await pool.query(
      `SELECT id, slug, name, category, rarity, visibility, price_coins, asset_url
       FROM cosmetics WHERE active = TRUE ORDER BY created_at DESC`
    );
    res.json(result.rows);
  } catch (err) {
    next(err);
  }
});

cosmeticsRouter.get('/mine', requireAuth, async (req: AuthedRequest, res, next) => {
  try {
    const result = await pool.query(
      `SELECT c.id, c.slug, c.name, c.category, c.rarity, c.visibility, c.asset_url, e.granted_at
       FROM cosmetic_entitlements e
       JOIN cosmetics c ON c.id = e.cosmetic_id
       WHERE e.user_id = $1`,
      [req.auth!.userId]
    );
    res.json(result.rows);
  } catch (err) {
    next(err);
  }
});
