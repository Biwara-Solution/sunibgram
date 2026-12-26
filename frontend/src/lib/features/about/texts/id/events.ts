import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const events: FeatureText = {
  title: 'Acara di Sunibgram: yang sedang ada di kampusmu',
  description:
    'Lihat apa yang ada di kampus, ikut, dan obrolkan. Semua mahasiswa bisa menambah acara. Acara resmi diperiksa admin sebelum tampil.',
  heading: 'Lihat ada apa minggu ini.',
  lead: 'Seminar, pertandingan, main board game di kantin. Semuanya punya waktu, tempat, dan penyelenggara.',
  onPage: 'Di halaman ini',
  sections: [
    {
      id: 'official',
      tab: 'Resmi',
      scene: 'official',
      name: 'Acara resmi diperiksa dulu',
      text: 'Penyelenggara melampirkan dokumen dari kampus atau fakultas. Admin membacanya sebelum acaranya tampil.',
      points: [
        'Ada tanda yang menunjukkan acaranya resmi',
        'Semua yang bisa membuka acaranya bisa membuka dokumennya',
        'Penyelenggara mendapat jawabannya di Activity',
      ],
      demo: 'Acara resmi diisi lengkap dengan dokumen, lalu dikirim untuk diperiksa',
    },
    {
      id: 'your-own',
      tab: 'Acaramu',
      scene: 'ownEvent',
      name: 'Tambah acaramu sendiri',
      text: 'Cukup judul, tempat, dan waktu. Acaranya langsung masuk kalender, tanpa diperiksa siapa pun.',
      points: [
        'Pilih untuk kampus mana saja',
        'Undang orang lewat pesan',
        'Kalau dibatalkan, semua yang ikut diberi tahu',
      ],
      demo: 'Acara main board game dibuat, dan dua orang diundang',
    },
    {
      id: 'talk',
      tab: 'Tanya jawab',
      scene: 'talk',
      name: 'Tanya sebelum datang',
      text: 'Setiap acara punya postingannya sendiri, untuk bertanya soal dress code atau berbagi foto sesudahnya.',
      points: [
        'Penyelenggara bisa menyematkan satu postingan di atas',
        'Urutkan dari yang terbaru atau yang teratas',
        'Kalau ikut, acaranya bisa kamu temukan lagi di Joined',
      ],
      demo: 'Seseorang ikut sebuah acara dan menulis pertanyaan di sana',
    },
    {
      id: 'going',
      tab: 'Rencanamu',
      scene: 'going',
      name: 'Simpan semua rencanamu',
      text: 'Tekan Join, dan acaranya masuk daftarmu. Berubah pikiran? Tombol yang sama untuk batal ikut.',
      points: [
        'Lihat hanya acara yang kamu ikuti',
        'Lihat satu kampus saja',
        'Hanya penyelenggara yang tahu berapa orang yang ikut',
      ],
      demo: 'Dua acara diikuti, lalu daftarnya disaring ke dua acara itu',
    },
  ],
  limits: {
    title: 'Yang perlu diisi.',
    rows: [
      { name: 'Jenis', text: 'Acara resmi butuh dokumen PDF atau Word, dan persetujuan admin.' },
      { name: 'Mulai dan selesai', text: 'Dua-duanya wajib diisi.' },
      { name: 'Tempat', text: 'Ruangan, aula, atau meja di kantin.' },
      { name: 'Detail', text: 'Sampai 2.000 karakter. Tulis apa yang perlu dibawa.' },
      { name: 'Kampus', text: 'Minimal satu.' },
      { name: 'Setelahnya', text: 'Kamu bisa mengubah atau membatalkan acaranya.' },
    ],
  },
};
