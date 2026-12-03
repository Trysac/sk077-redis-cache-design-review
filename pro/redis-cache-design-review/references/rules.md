# Rules with before and after

## SK077-R01 SET without TTL

```js
// before
await redis.set('user:' + id, json);
// after
await redis.set('user:' + id, json, 'EX', 300 + Math.floor(Math.random() * 30));
```

## SK077-R02 key without namespace

```js
// before
await redis.get('u' + id);
// after
await redis.get('user:v1:' + id);
```

## SK077-R03 unbounded key

```js
// before
await cache.get('search:' + req.url);
// after
await cache.get('search:' + normalizedTerm.slice(0, 64));
```

## SK077-R04 write without invalidation

```js
// before
await db.query('UPDATE users SET name = ? WHERE id = ?', [name, id]);
// after
await db.query('UPDATE users SET name = ? WHERE id = ?', [name, id]);
await redis.del('user:' + id);
```

## SK077-R05 stampede

```js
// before
let v = await redis.get(k);
if (!v) { v = await load(); await redis.set(k, v, 'EX', 60); }
// after
let v = await redis.get(k);
if (!v) {
  const release = await acquireLock('lock:' + k);
  v = await load();
  await redis.set(k, v, 'EX', 60 + Math.floor(Math.random() * 10));
  await release();
}
```

## SK077-R06 KEYS

```js
// before
const all = await redis.keys('user:*');
// after
for await (const key of redis.scanIterator({ MATCH: 'user:*', COUNT: 100 })) { use(key); }
```
