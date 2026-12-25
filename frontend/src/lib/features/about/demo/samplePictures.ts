import { say } from './samplePeople.ts';

/** The photo that Tania sends: her spare ticket on a table. */
export const ticket = () =>
  `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 320" font-family="Georgia, serif" fill="#2b2520">
<rect width="480" height="320" fill="#6b5344"/><path d="M0 70h480M0 160h480M0 250h480" stroke="#5c4639" stroke-width="3"/>
<g transform="rotate(-7 240 160)"><path d="M74 88h332v44a18 18 0 0 0 0 36v64H74v-64a18 18 0 0 0 0-36z" fill="#00000038" transform="translate(6 9)"/>
<path d="M74 88h332v44a18 18 0 0 0 0 36v64H74v-64a18 18 0 0 0 0-36z" fill="#f1e6cf"/><path d="M322 96v128" stroke="#2b2520" stroke-width="2" stroke-dasharray="5 6"/>
<text x="98" y="140" font-size="31" font-weight="700">${say('Film night', 'Malam film')}</text><text x="98" y="172" font-size="18">1962, ${say('with subtitles', 'dengan takarir')}</text>
<text x="98" y="208" font-size="18">19:00</text><text x="364" y="150" font-size="17" text-anchor="middle">${say('Row', 'Baris')}</text><text x="364" y="196" font-size="42" font-weight="700" text-anchor="middle">C7</text></g></svg>`)}`;

/** A voice note without a sound, as long as this. */
export function silence(seconds: number) {
  const rate = 8000;
  const size = rate * seconds;
  const wav = new DataView(new ArrayBuffer(44 + size));
  const word = (at: number, text: string) => [...text].forEach((c, i) => wav.setUint8(at + i, c.charCodeAt(0)));
  word(0, 'RIFF');
  wav.setUint32(4, 36 + size, true);
  word(8, 'WAVEfmt ');
  wav.setUint32(16, 16, true);
  wav.setUint16(20, 1, true);
  wav.setUint16(22, 1, true);
  wav.setUint32(24, rate, true);
  wav.setUint32(28, rate, true);
  wav.setUint16(32, 1, true);
  wav.setUint16(34, 8, true);
  word(36, 'data');
  wav.setUint32(40, size, true);
  // With 8 bits, 128 is the middle: no sound.
  new Uint8Array(wav.buffer, 44).fill(128);
  return URL.createObjectURL(new Blob([wav.buffer], { type: 'audio/wav' }));
}
