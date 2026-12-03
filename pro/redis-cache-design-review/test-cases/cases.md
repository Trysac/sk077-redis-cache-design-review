# Test cases

Each input is an inert sample; the expected findings follow.

## 1. SET without TTL: R01

```js
await redis.set('user:' + id, v);
```

## 2. Key naming: R02 for the second line only

```js
await redis.get('user:' + id);
await redis.get('u' + id);
```

## 3. Full query string in the key: R03

```js
await cache.get('search:' + req.url);
```

## 4. UPDATE without invalidation: R04

```js
const redis = require('redis');
await db.query('UPDATE users SET name = 1');
```

## 5. get-miss-set without lock: R05

```js
const v = await redis.get('k:1');
if (!v) await redis.set('k:1', await load(), 'EX', 60);
```

## 6. KEYS: R06

```js
await redis.keys('*');
```

## 7. Clean code: no findings, exit 0

```js
await redis.set('user:' + id, v, 'EX', 60);
```
