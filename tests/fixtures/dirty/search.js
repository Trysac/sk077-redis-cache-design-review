// inert sample, never executed
async function search(req) {
  const hit = await cache.get("search:" + req.url);
  if (hit) return hit;
  const value = await compute(req);
  await cache.set("search:" + req.url, value, "EX", 60);
  return value;
}
