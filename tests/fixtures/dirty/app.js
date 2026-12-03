// inert sample, never executed
const redis = require("redis");
async function load(id) {
  await redis.set("u" + id, JSON.stringify(id));
  await redis.keys("*");
}
