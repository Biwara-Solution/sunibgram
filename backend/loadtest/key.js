// Prints the two values that seed.sql needs, so the server can open the messages in it:
// the key of a room, sealed with CHAT_MASTER_KEY, and one message, sealed with the key of the room.
const { createCipheriv, randomBytes } = require('node:crypto');

const seal = (key, plain) => {
  const nonce = randomBytes(12);
  const cipher = createCipheriv('aes-256-gcm', key, nonce);
  return Buffer.concat([nonce, cipher.update(plain), cipher.final(), cipher.getAuthTag()]).toString('base64');
};
const given = process.env.CHAT_MASTER_KEY ?? '';
const decoded = Buffer.from(given, 'base64');
const room = randomBytes(32);
console.log(`-v room_key=${seal(decoded.length === 32 ? decoded : Buffer.from(given), room)}`);
console.log(`-v message=${seal(room, 'Message from the seed')}`);
