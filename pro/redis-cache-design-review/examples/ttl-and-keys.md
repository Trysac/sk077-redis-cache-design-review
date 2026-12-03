# TTL and key examples

Before:

```js
await redis.set('u' + id, JSON.stringify(user));
```

After:

```js
await redis.set('user:' + id, JSON.stringify(user), 'EX', 300);
```
