# Stampede example

Before:

```js
const hit = await cache.get('report:' + id);
if (!hit) {
  const value = await build(id);
  await cache.set('report:' + id, value, 'EX', 60);
}
```

After:

```js
const hit = await cache.get('report:' + id);
if (!hit) {
  const release = await acquireLock('lock:report:' + id);
  const value = await build(id);
  await cache.set('report:' + id, value, 'EX', 60 + Math.floor(Math.random() * 10));
  await release();
}
```
