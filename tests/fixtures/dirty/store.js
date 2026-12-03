// inert sample, never executed
const redis = require("redis");
async function rename(db, id, name) {
  await db.query("UPDATE users SET name = ? WHERE id = ?", [name, id]);
}
