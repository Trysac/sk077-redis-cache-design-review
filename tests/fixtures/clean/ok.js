// inert sample, never executed
const redis = require("redis");
async function load(id) {
  await redis.set("user:" + id, "v", "EX", 60);
}
async function rename(db, id, name) {
  await db.query("UPDATE users SET name = ? WHERE id = ?", [name, id]);
  await redis.del("user:" + id);
}
async function cached(id) {
  const hit = await redis.get("user:" + id);
  if (hit) return hit;
  const release = await acquireLock("user:" + id);
  await redis.set("user:" + id, "v", "EX", 60 + Math.random() * 10);
  release();
}
